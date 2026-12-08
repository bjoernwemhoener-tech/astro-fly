use egui::{Color32, CornerRadius, Frame, Margin, Stroke, Style, Visuals};

// Faithful dark color palette matching the original macOS SwiftUI app
pub const BG_BAR: Color32 = Color32::from_rgb(26, 26, 26); // white: 0.10
pub const BG_TAB_BAR: Color32 = Color32::from_rgb(31, 31, 31); // white: 0.12
pub const BG_CARD: Color32 = Color32::from_rgb(36, 36, 36); // white: 0.14
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(38, 38, 38); // white: 0.15
pub const BG_INPUT_CARD: Color32 = Color32::from_rgb(41, 41, 41); // white: 0.16
pub const BG_TAB_ACTIVE: Color32 = Color32::from_rgb(56, 56, 56); // white: 0.22
pub const BG_VALUE_BADGE: Color32 = Color32::from_rgb(30, 30, 30);

pub const DIVIDER: Color32 = Color32::from_rgb(54, 54, 54);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(230, 230, 230); // white: 0.90
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(204, 204, 204); // white: 0.80
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 148, 148); // white: 0.58
pub const TEXT_DIM: Color32 = Color32::from_rgb(115, 115, 115); // white: 0.45

pub const ACCENT_BLUE: Color32 = Color32::from_rgb(10, 132, 255);
pub const COLOR_GREEN: Color32 = Color32::from_rgb(48, 209, 88);
pub const COLOR_ORANGE: Color32 = Color32::from_rgb(255, 159, 10);
pub const COLOR_YELLOW: Color32 = Color32::from_rgb(255, 214, 10);
pub const COLOR_CYAN: Color32 = Color32::from_rgb(100, 210, 255);

pub const LABEL_WIDTH: f32 = 140.0;

pub fn apply_astro_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG_SIDEBAR;
    visuals.window_fill = BG_SIDEBAR;
    visuals.extreme_bg_color = BG_BAR;
    visuals.faint_bg_color = BG_CARD;
    visuals.selection.bg_fill = ACCENT_BLUE;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.hyperlink_color = ACCENT_BLUE;

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, DIVIDER);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(52, 52, 54);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(50, 50, 52);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(66, 66, 70);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(64, 64, 68);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);

    visuals.widgets.active.bg_fill = ACCENT_BLUE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(4);

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.slider_width = 140.0;
    style.spacing.button_padding = egui::vec2(8.0, 3.0);
    ctx.set_style(style);
}

pub fn section_card() -> Frame {
    Frame::NONE
        .fill(BG_CARD)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(12))
}

pub fn sub_card(fill: Color32) -> Frame {
    Frame::NONE
        .fill(fill)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(10))
}

pub fn tab_header(ui: &mut egui::Ui, title: &str, reset_tooltip: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title)
                .size(13.0)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn = ui
                .button(egui::RichText::new("↺ Standardwerte").size(11.0))
                .on_hover_text(reset_tooltip);
            if btn.clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

pub fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(
        egui::RichText::new(title)
            .size(12.0)
            .strong()
            .color(TEXT_PRIMARY),
    );
}

pub fn labeled_row(ui: &mut egui::Ui, label: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(LABEL_WIDTH, 20.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.label(egui::RichText::new(label).size(11.0).color(TEXT_SECONDARY));
            },
        );
        add_contents(ui);
    });
}
