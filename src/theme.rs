use eframe::egui::{self, Color32, Rounding, Stroke, Vec2};

#[allow(dead_code)]
#[derive(Clone)]
pub struct Palette {
    pub bg: Color32,
    pub bg_panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            bg: Color32::from_rgb(24, 22, 32),
            bg_panel: Color32::from_rgb(30, 27, 40),
            surface: Color32::from_rgb(41, 37, 53),
            surface_hover: Color32::from_rgb(52, 47, 67),
            surface_active: Color32::from_rgb(61, 55, 78),
            accent: Color32::from_rgb(178, 165, 255),
            accent_hover: Color32::from_rgb(196, 186, 255),
            accent_text: Color32::from_rgb(24, 22, 32),
            text_primary: Color32::from_rgb(237, 234, 245),
            text_secondary: Color32::from_rgb(181, 175, 200),
            text_muted: Color32::from_rgb(129, 123, 148),
            success: Color32::from_rgb(163, 224, 194),
            warning: Color32::from_rgb(255, 214, 165),
            danger: Color32::from_rgb(255, 173, 173),
        }
    }
}

pub const RADIUS_LG: f32 = 20.0;
pub const RADIUS_MD: f32 = 14.0;
pub const RADIUS_SM: f32 = 10.0;
pub const RADIUS_PILL: f32 = 999.0;

pub fn apply_style(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();

    let rounding_widgets = Rounding::same(RADIUS_SM);

    for w in [
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        w.rounding = rounding_widgets;
        w.bg_stroke = Stroke::NONE;
    }

    style.visuals.widgets.noninteractive.bg_fill = p.bg_panel;
    style.visuals.widgets.inactive.bg_fill = p.surface;
    style.visuals.widgets.hovered.bg_fill = p.surface_hover;
    style.visuals.widgets.active.bg_fill = p.surface_active;
    style.visuals.widgets.open.bg_fill = p.surface_active;

    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_secondary);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.accent_text);

    style.visuals.window_rounding = Rounding::same(RADIUS_LG);
    style.visuals.window_fill = p.bg;
    style.visuals.panel_fill = p.bg;
    style.visuals.extreme_bg_color = p.bg_panel;
    style.visuals.faint_bg_color = p.surface;
    style.visuals.selection.bg_fill = p.accent;
    style.visuals.selection.stroke = Stroke::new(1.0, p.accent_text);

    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(18.0, 10.0);
    style.spacing.window_margin = egui::Margin::same(22.0);

    ctx.set_style(style);
}