use crate::theme::{self, Palette};
use crate::titlebar;
use crate::widgets::{self, ButtonIcon, ProcessState};
use crossbeam_channel::{Receiver, Sender};
use eframe::egui;
use rfd::FileDialog;
use std::path::PathBuf;

pub struct PeklApp {
    palette: Palette,

    input_file: Option<PathBuf>,
    output_file: Option<PathBuf>,

    logs: Vec<String>,
    log_sender: Sender<String>,
    log_receiver: Receiver<String>,

    state: ProcessState,
}

impl PeklApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let palette = Palette::default();
        theme::apply_style(&cc.egui_ctx, &palette);

        let (tx, rx) = crossbeam_channel::unbounded();

        Self {
            palette,
            input_file: None,
            output_file: None,
            logs: Vec::new(),
            log_sender: tx,
            log_receiver: rx,
            state: ProcessState::Idle,
        }
    }

    fn pick_input_file(&mut self) {
        if let Some(path) = FileDialog::new().add_filter("Zip Archive", &["zip"]).pick_file() {
            self.input_file = Some(path);
            self.state = ProcessState::Idle;
            self.push_log("File selected. Click 'Export' to start.");
        }
    }

    fn start_process(&mut self) {
        let Some(in_path) = self.input_file.clone() else { return };

        let default_name = format!(
            "{}_deobf.zip",
            in_path.file_stem().unwrap_or_default().to_string_lossy()
        );

        let Some(out_path) = FileDialog::new()
            .add_filter("Zip Archive", &["zip"])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };

        self.output_file = Some(out_path.clone());
        self.state = ProcessState::Processing;
        self.push_log("Starting process...");

        let tx = self.log_sender.clone();
        std::thread::spawn(move || {
            let result = crate::deobfuscator::deobfuscate(&in_path, &out_path, &tx);
            if let Err(e) = result {
                let _ = tx.send(format!("ERROR::{}", e));
            }
            let _ = tx.send("DONE".to_string());
        });
    }

    fn push_log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
    }

    fn poll_logs(&mut self) {
        while let Ok(msg) = self.log_receiver.try_recv() {
            if msg == "DONE" {
                if self.state == ProcessState::Processing {
                    self.state = ProcessState::Done;
                }
            } else if let Some(err) = msg.strip_prefix("ERROR::") {
                self.state = ProcessState::Error;
                self.logs.push(format!("Error: {err}"));
            } else {
                self.logs.push(msg);
            }
        }
    }

    fn handle_drop(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if let Some(dropped) = i.raw.dropped_files.first() {
                if let Some(path) = &dropped.path {
                    if path.extension().map(|e| e == "zip").unwrap_or(false) {
                        self.input_file = Some(path.clone());
                        self.state = ProcessState::Idle;
                        self.logs.push(format!("File loaded: {}", path.display()));
                    } else {
                        self.logs.push("Only .zip files are supported.".to_string());
                    }
                }
            }
        });
    }

    fn ui_header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("PEKL")
                    .size(24.0)
                    .strong()
                    .color(self.palette.text_primary),
            );
            ui.label(
                egui::RichText::new("REPACKER")
                    .size(24.0)
                    .color(self.palette.accent),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::status_pill(ui, &self.palette, self.state);
            });
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Deobfuscates and exports Zip archives")
                .size(12.5)
                .color(self.palette.text_muted),
        );
    }

    fn ui_drop_zone(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let file_name = self
            .input_file
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string());

        let clicked = widgets::drop_zone(ui, ctx, &self.palette, file_name.as_deref());
        if clicked {
            self.pick_input_file();
        }
    }

    fn ui_actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, &self.palette, "Select File", ButtonIcon::Folder) {
                self.pick_input_file();
            }

            let can_process = self.input_file.is_some() && self.state != ProcessState::Processing;
            if widgets::primary_button(ui, &self.palette, "Export", ButtonIcon::Export, can_process) {
                self.start_process();
            }

            if self.state == ProcessState::Processing {
                ui.add_space(6.0);
                ui.spinner();
                ui.label(
                    egui::RichText::new("Processing...")
                        .color(self.palette.text_secondary),
                );
            }
        });
    }
}

impl eframe::App for PeklApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_logs();

        egui::TopBottomPanel::top("custom_titlebar")
            .exact_height(titlebar::TITLEBAR_HEIGHT)
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                titlebar::custom_titlebar(ctx, ui, &self.palette, "Pekl Repacker");
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(self.palette.bg)
                    .rounding(egui::Rounding {
                        nw: 0.0,
                        ne: 0.0,
                        sw: theme::RADIUS_LG,
                        se: theme::RADIUS_LG,
                    })
                    .inner_margin(egui::Margin::same(24.0)),
            )
            .show(ctx, |ui| {
                self.ui_header(ui);
                ui.add_space(18.0);

                self.ui_drop_zone(ui, ctx);
                self.handle_drop(ctx);

                ui.add_space(14.0);
                self.ui_actions(ui);

                ui.add_space(18.0);
                widgets::log_panel(ui, &self.palette, &self.logs);
            });

        if self.state == ProcessState::Processing {
            ctx.request_repaint();
        }
    }
}