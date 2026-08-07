# Pekl Repacker

[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-blue?style=flat-square&logo=windows)](https://github.com/)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)](LICENSE)

Pekl Repacker is a high-performance utility designed to repair, deobfuscate, and repack obfuscated Minecraft ZIP resource packs. It resolves multi-disk ZIP header tricks, recalculates corrupted PNG chunk checksums (IDAT Adler-32 and CRC-32), and exports clean, fully functional archives.

## Purpose

Minecraft resource packs often utilize header obfuscation (such as zeroed or corrupted ZIP End of Central Directory fields and malformed PNG chunk CRCs) to prevent extraction and modification. 

## Building from Source

### Prerequisites

- [Rust Toolchain](https://www.rust-lang.org/) (edition 2024 / 1.80+)

### Build Instructions

```bash
# Clone repository
git clone https://github.com/fraiocc/pekl.git
cd pekl

# Build release binary
cargo build --release
```

## Disclaimer

This software is designed strictly for educational, research, and recovery purposes—specifically to assist server owners in understanding obfuscation mechanics and recovering or auditing their own Minecraft resource packs. The authors and contributors accept no responsibility or liability for any misuse, unauthorized extraction, or copyright infringement committed using this tool.

## License

This project is licensed under the [GNU General Public License v3.0](LICENSE).
