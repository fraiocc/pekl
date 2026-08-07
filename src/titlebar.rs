use crate::theme::{Palette, RADIUS_LG};
use eframe::egui::{self, Color32, Rounding, Sense, Stroke, Vec2, ViewportCommand};

pub const TITLEBAR_HEIGHT: f32 = 40.0;

#[derive(Clone, Copy, PartialEq)]
enum WinIcon {
    Close,
    Maximize,
    Minimize,
}

pub fn custom_titlebar(ctx: &egui::Context, ui: &mut egui::Ui, p: &Palette, title: &str) {
    let full = ui.available_rect_before_wrap();
    let rect = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), TITLEBAR_HEIGHT));

    let rounding = Rounding {
        nw: RADIUS_LG,
        ne: RADIUS_LG,
        sw: 0.0,
        se: 0.0,
    };
    ui.painter().rect_filled(rect, rounding, p.bg_panel);

    let drag_response = ui.interact(rect, egui::Id::new("titlebar_drag"), Sense::click_and_drag());
    if drag_response.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag_response.double_clicked() {
        toggle_maximize(ctx);
    }

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 4.0, p.accent);
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(title)
                    .size(12.5)
                    .color(p.text_secondary)
                    .strong(),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if window_icon_button(ui, p, WinIcon::Close, p.danger).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                if window_icon_button(ui, p, WinIcon::Maximize, p.surface_hover).clicked() {
                    toggle_maximize(ctx);
                }
                if window_icon_button(ui, p, WinIcon::Minimize, p.surface_hover).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
            });
        });
    });
}

fn toggle_maximize(ctx: &egui::Context) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
}

fn window_icon_button(ui: &mut egui::Ui, p: &Palette, icon: WinIcon, hover_color: Color32) -> egui::Response {
    let size = Vec2::new(32.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let bg = if response.hovered() { hover_color } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, Rounding::same(8.0), bg);

    let stroke_color = if response.hovered() { p.text_primary } else { p.text_muted };
    let stroke = Stroke::new(1.3, stroke_color);
    let c = rect.center();

    match icon {
        WinIcon::Close => {
            let r = 4.0;
            ui.painter().line_segment([c + Vec2::new(-r, -r), c + Vec2::new(r, r)], stroke);
            ui.painter().line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
        }
        WinIcon::Maximize => {
            let half = 4.5;
            let square = egui::Rect::from_center_size(c, Vec2::splat(half * 2.0));
            ui.painter().rect_stroke(square, Rounding::same(1.5), stroke);
        }
        WinIcon::Minimize => {
            let r = 4.5;
            ui.painter().line_segment([c + Vec2::new(-r, 0.0), c + Vec2::new(r, 0.0)], stroke);
        }
    }

    response
}