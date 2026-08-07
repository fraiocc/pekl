use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use crossbeam_channel::Sender;

pub fn deobfuscate(in_path: &Path, out_path: &Path, logger: &Sender<String>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut file_bytes = fs::read(in_path).map_err(|e| format!("Failed to open file: {}", e))?;
    patch_eocd(&mut file_bytes);
    
    let cursor = std::io::Cursor::new(file_bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| format!("Failed to read archive: {}", e))?;

    let out_file = fs::File::create(out_path).map_err(|e| format!("Failed to create output file: {}", e))?;
    let mut zip_writer = zip::ZipWriter::new(out_file);

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| format!("Failed to index file: {}", e))?;
        let name = file.name().to_string();
        let is_dir = file.is_dir();

        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(file.unix_mode().unwrap_or(0o755));

        if is_dir {
            zip_writer.add_directory(&name, options).map_err(|e| format!("Failed to add directory: {}", e))?;
        } else {
            zip_writer.start_file(&name, options).map_err(|e| format!("Failed to write file ({}): {}", name, e))?;
            
            if name.to_lowercase().ends_with(".png") {
                let mut buffer = Vec::new();
                match read_png(&mut file, &mut buffer) {
                    Ok(_) => {
                        fix_png_adler(&mut buffer);
                        fix_png_crc(&mut buffer);
                        zip_writer.write_all(&buffer).map_err(|e| format!("Failed to write PNG data ({}): {}", name, e))?;
                    }
                    Err(e) => {
                        let err_str = e.to_string();
                        if err_str.to_lowercase().contains("checksum") || err_str.to_lowercase().contains("crc") {
                            let _ = logger.send(format!("Warning ({}): Invalid CRC checksum ignored", name));
                            if !buffer.is_empty() {
                                fix_png_adler(&mut buffer);
                                fix_png_crc(&mut buffer);
                                let _ = zip_writer.write_all(&buffer);
                            }
                        } else {
                            return Err(format!("Error reading PNG ({}): {}", name, e).into());
                        }
                    }
                }
            } else {
                let mut chunk = [0u8; 8192];
                loop {
                    match file.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            zip_writer.write_all(&chunk[..n])
                                .map_err(|e| format!("Failed to write chunk for {}: {}", name, e))?;
                        }
                        Err(e) => {
                            let err_str = e.to_string();
                            if err_str.to_lowercase().contains("checksum") || err_str.to_lowercase().contains("crc") {
                                let _ = logger.send(format!("Warning ({}): Invalid CRC checksum ignored", name));
                                break;
                            } else {
                                return Err(format!("Error reading stream for {}: {}", name, e).into());
                            }
                        }
                    }
                }
            }
        }
    }

    zip_writer.finish().map_err(|e| format!("Failed to complete zip file: {}", e))?;
    let _ = logger.send(format!("Success! File saved: {}", out_path.display()));
    Ok(())
}

const MAX_PNG_CHUNK_SIZE: usize = 64 * 1024 * 1024;

fn read_png<R: Read>(reader: &mut R, buffer: &mut Vec<u8>) -> std::io::Result<()> {
    let mut sig = [0u8; 8];
    reader.read_exact(&mut sig)?;
    buffer.extend_from_slice(&sig);

    let signature: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if sig != signature {
        reader.read_to_end(buffer)?;
        return Ok(());
    }

    loop {
        let mut chunk_header = [0u8; 8];
        match reader.read_exact(&mut chunk_header) {
            Ok(_) => {
                buffer.extend_from_slice(&chunk_header);
                let length = u32::from_be_bytes(chunk_header[0..4].try_into().unwrap()) as usize;
                if length > MAX_PNG_CHUNK_SIZE {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "PNG chunk length exceeds safety limit",
                    ));
                }
                let chunk_type = &chunk_header[4..8];
                
                let mut chunk_data = vec![0u8; length + 4];
                reader.read_exact(&mut chunk_data)?;
                buffer.extend_from_slice(&chunk_data);

                if chunk_type == b"IEND" {
                    break;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

fn fix_png_crc(buffer: &mut Vec<u8>) {
    let signature: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if buffer.len() < 8 || &buffer[0..8] != &signature {
        return; 
    }

    let mut i = 8;
    while i + 8 <= buffer.len() {
        let length = u32::from_be_bytes(buffer[i..i + 4].try_into().unwrap()) as usize;
        
        if i + 12 + length > buffer.len() {
            break; 
        }

        let mut hasher = crc32fast::Hasher::new();
        hasher.update(&buffer[i + 4..i + 8 + length]);
        let correct_crc = hasher.finalize();

        buffer[i + 8 + length..i + 12 + length].copy_from_slice(&correct_crc.to_be_bytes());

        i += 12 + length;
    }
}

fn fix_png_adler(buffer: &mut Vec<u8>) {
    let signature: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if buffer.len() < 8 || &buffer[0..8] != &signature {
        return;
    }

    let mut idat_ranges = Vec::new();
    let mut idat_data = Vec::new();

    let mut i = 8;
    while i + 8 <= buffer.len() {
        let length = u32::from_be_bytes(buffer[i..i + 4].try_into().unwrap()) as usize;
        
        if i + 12 + length > buffer.len() {
            break;
        }

        let chunk_type = &buffer[i + 4..i + 8];
        if chunk_type == b"IDAT" {
            idat_ranges.push((i + 8, i + 8 + length));
            idat_data.extend_from_slice(&buffer[i + 8..i + 8 + length]);
        }

        i += 12 + length;
    }

    if idat_data.len() > 6 {
        let deflate_stream = &idat_data[2..idat_data.len() - 4];
        let mut decoder = flate2::read::DeflateDecoder::new(deflate_stream);
        let mut uncompressed = Vec::new();
        if decoder.read_to_end(&mut uncompressed).is_ok() && !uncompressed.is_empty() {
            let mut adler = adler::Adler32::new();
            adler.write_slice(&uncompressed);
            let correct_adler = adler.checksum();

            let adler_bytes = correct_adler.to_be_bytes();
            let len = idat_data.len();
            idat_data[len - 4..len].copy_from_slice(&adler_bytes);

            let mut data_idx = 0;
            for (start, end) in idat_ranges {
                let chunk_len = end - start;
                buffer[start..end].copy_from_slice(&idat_data[data_idx..data_idx + chunk_len]);
                data_idx += chunk_len;
            }
        }
    }
}

fn patch_eocd(buffer: &mut Vec<u8>) {
    if buffer.len() < 22 {
        return;
    }

    let max_comment_search = 65535 + 22;
    let search_start = if buffer.len() > max_comment_search {
        buffer.len() - max_comment_search
    } else {
        0
    };

    let mut eocd_pos = None;
    for i in (search_start..=buffer.len() - 22).rev() {
        if buffer[i..i+4] == [0x50, 0x4B, 0x05, 0x06] {
            let comment_len = u16::from_le_bytes(buffer[i+20..i+22].try_into().unwrap()) as usize;
            if i + 22 + comment_len == buffer.len() {
                eocd_pos = Some(i);
                break;
            } else if eocd_pos.is_none() {
                eocd_pos = Some(i);
            }
        }
    }

    if let Some(pos) = eocd_pos {
        buffer[pos + 4] = 0;
        buffer[pos + 5] = 0;
        buffer[pos + 6] = 0;
        buffer[pos + 7] = 0;

        let cd_size = u32::from_le_bytes(buffer[pos+12..pos+16].try_into().unwrap());
        let cd_offset = u32::from_le_bytes(buffer[pos+16..pos+20].try_into().unwrap());

        let entries_on_disk = u16::from_le_bytes(buffer[pos+8..pos+10].try_into().unwrap());
        let entries_total   = u16::from_le_bytes(buffer[pos+10..pos+12].try_into().unwrap());

        if (entries_on_disk == 0 || entries_on_disk == 0xFFFF) && cd_size > 0 {
            let cd_start = cd_offset as usize;
            let cd_end = (cd_offset + cd_size) as usize;

            if cd_end <= buffer.len() {
                let mut count: u16 = 0;
                let mut i = cd_start;
                while i + 46 <= cd_end {
                    if buffer[i..i+4] == [0x50, 0x4B, 0x01, 0x02] {
                        count = count.saturating_add(1);
                        let fname_len = u16::from_le_bytes(buffer[i+28..i+30].try_into().unwrap()) as usize;
                        let extra_len = u16::from_le_bytes(buffer[i+30..i+32].try_into().unwrap()) as usize;
                        let comment_len = u16::from_le_bytes(buffer[i+32..i+34].try_into().unwrap()) as usize;
                        i += 46 + fname_len + extra_len + comment_len;
                    } else {
                        i += 1;
                    }
                }

                if count > 0 {
                    let count_bytes = count.to_le_bytes();
                    buffer[pos + 8..pos + 10].copy_from_slice(&count_bytes);
                    if entries_total == 0 || entries_total == 0xFFFF {
                        buffer[pos + 10..pos + 12].copy_from_slice(&count_bytes);
                    }
                }
            }
        }
    }
}
