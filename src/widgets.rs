use crate::theme::{Palette, RADIUS_LG, RADIUS_MD, RADIUS_PILL};
use eframe::egui::{self, Color32, Rounding, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq)]
pub enum ProcessState {
    Idle,
    Processing,
    Done,
    Error,
}

pub fn status_pill(ui: &mut egui::Ui, p: &Palette, state: ProcessState) {
    let (bg, text, label) = match state {
        ProcessState::Idle => (p.surface, p.text_secondary, "Idle"),
        ProcessState::Processing => (p.accent, p.accent_text, "Processing"),
        ProcessState::Done => (p.success, Color32::from_rgb(20, 40, 30), "Completed"),
        ProcessState::Error => (p.danger, Color32::from_rgb(50, 20, 20), "Error"),
    };

    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(RADIUS_PILL))
        .inner_margin(egui::Margin::symmetric(14.0, 5.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).color(text).strong().size(12.5));
        });
}

pub fn drop_zone(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    p: &Palette,
    selected_file: Option<&str>,
) -> bool {
    let desired_size = Vec2::new(ui.available_width(), 120.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());

    let is_hovered_drag = ctx.input(|i| !i.raw.hovered_files.is_empty());
    let is_hovered_mouse = response.hovered();

    let fill = if is_hovered_drag || is_hovered_mouse {
        p.surface_hover
    } else {
        p.surface
    };

    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(RADIUS_MD), fill);

    if is_hovered_drag {
        painter.rect_stroke(
            rect.shrink(3.0),
            Rounding::same(RADIUS_MD - 3.0),
            Stroke::new(2.0, p.accent),
        );
    }

    let (title, subtitle) = match selected_file {
        Some(name) => (name.to_string(), "Click to change or drag a new file".to_string()),
        None => ("Drag & Drop".to_string(), "or click to select · .zip".to_string()),
    };

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(rect.height() / 2.0 - 22.0);
            ui.label(
                egui::RichText::new(title)
                    .size(16.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                egui::RichText::new(subtitle)
                    .size(12.5)
                    .color(p.text_muted),
            );
        });
    });

    response.clicked()
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum ButtonIcon {
    Folder,
    Export,
    None,
}

fn draw_button_icon(ui: &mut egui::Ui, icon: ButtonIcon, color: Color32) {
    let size = Vec2::new(16.0, 16.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let stroke = Stroke::new(1.4, color);
    let c = rect.center();

    match icon {
        ButtonIcon::None => {}
        ButtonIcon::Folder => {
            let body = egui::Rect::from_min_max(
                rect.min + Vec2::new(0.0, 4.0),
                rect.max - Vec2::new(0.0, 1.0),
            );
            ui.painter().rect_stroke(body, Rounding::same(2.0), stroke);
            let tab = egui::Rect::from_min_size(rect.min + Vec2::new(1.0, 2.0), Vec2::new(6.0, 3.0));
            ui.painter().rect_filled(tab, Rounding::same(1.0), color);
        }
        ButtonIcon::Export => {
            ui.painter().line_segment([c + Vec2::new(0.0, 5.0), c + Vec2::new(0.0, -4.0)], stroke);
            ui.painter().line_segment([c + Vec2::new(0.0, -4.0), c + Vec2::new(-3.5, -0.5)], stroke);
            ui.painter().line_segment([c + Vec2::new(0.0, -4.0), c + Vec2::new(3.5, -0.5)], stroke);
            ui.painter().line_segment(
                [rect.min + Vec2::new(1.0, 14.0), rect.max - Vec2::new(1.0, 2.0)],
                stroke,
            );
        }
    }
}

pub fn primary_button(ui: &mut egui::Ui, p: &Palette, label: &str, icon: ButtonIcon, enabled: bool) -> bool {
    let text_color = if enabled { p.accent_text } else { p.text_muted };
    let fill = if enabled { p.accent } else { p.surface };

    let inner = |ui: &mut egui::Ui| {
        ui.horizontal(|ui| {
            draw_button_icon(ui, icon, text_color);
            ui.add_space(4.0);
            ui.label(egui::RichText::new(label).strong().color(text_color));
        });
    };

    let button_frame = egui::Frame::none()
        .fill(fill)
        .rounding(Rounding::same(RADIUS_PILL))
        .inner_margin(egui::Margin::symmetric(18.0, 10.0));

    let response = ui
        .add_enabled_ui(enabled, |ui| button_frame.show(ui, inner))
        .inner
        .response;
    let response = response.interact(Sense::click());

    if enabled && response.hovered() {
        ui.painter().rect_filled(
            response.rect,
            Rounding::same(RADIUS_PILL),
            Color32::from_white_alpha(18),
        );
    }

    response.clicked() && enabled
}

pub fn secondary_button(ui: &mut egui::Ui, p: &Palette, label: &str, icon: ButtonIcon) -> bool {
    let inner = |ui: &mut egui::Ui| {
        ui.horizontal(|ui| {
            draw_button_icon(ui, icon, p.text_primary);
            ui.add_space(4.0);
            ui.label(egui::RichText::new(label).color(p.text_primary));
        });
    };

    let button_frame = egui::Frame::none()
        .fill(p.surface)
        .rounding(Rounding::same(RADIUS_PILL))
        .inner_margin(egui::Margin::symmetric(16.0, 8.0));

    let response = button_frame.show(ui, inner).response;
    let response = response.interact(Sense::click());

    if response.hovered() {
        ui.painter().rect_filled(
            response.rect,
            Rounding::same(RADIUS_PILL),
            Color32::from_white_alpha(14),
        );
    }

    response.clicked()
}

pub fn log_panel(ui: &mut egui::Ui, p: &Palette, logs: &[String]) {
    egui::Frame::none()
        .fill(p.bg_panel)
        .rounding(Rounding::same(RADIUS_LG))
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("Log")
                    .strong()
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .max_height(180.0)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if logs.is_empty() {
                        ui.label(
                            egui::RichText::new("No logs yet.")
                                .color(p.text_muted)
                                .italics(),
                        );
                    }
                    for log in logs {
                        ui.label(
                            egui::RichText::new(log)
                                .monospace()
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                    }
                });
        });
}