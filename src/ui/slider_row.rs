use crate::ui::theme::{BG_VALUE_BADGE, LABEL_WIDTH, TEXT_DIM, TEXT_PRIMARY, TEXT_SECONDARY};
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Slider, Ui};

pub struct SliderResponse {
    pub changed: bool,
    pub committed: bool,
}

/// Faithful port of `AstroSliderRow.swift`:
/// Right-aligned label + info icon (with tooltip), compact slider, monospaced value badge, and reset `×` button.
#[allow(clippy::too_many_arguments)]
pub fn astro_slider_row(
    ui: &mut Ui,
    title: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    default_value: f64,
    decimals: usize,
    help_text: Option<&str>,
) -> SliderResponse {
    let mut changed = false;
    let mut committed = false;

    let is_default = (*value - default_value).abs() < (step / 2.0);
    let formatted_val = format!("{:.prec$}", *value, prec = decimals);
    let formatted_def = format!("{:.prec$}", default_value, prec = decimals);

    let row_resp = ui.horizontal(|ui| {
        // Right-aligned title + optional info icon
        let label_resp = ui.allocate_ui_with_layout(
            egui::vec2(LABEL_WIDTH, 20.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if help_text.is_some() {
                    ui.label(RichText::new("ⓘ").size(10.0).color(TEXT_DIM));
                }
                ui.label(RichText::new(title).size(11.0).color(TEXT_SECONDARY));
            },
        );
        if let Some(help) = help_text {
            label_resp.response.on_hover_text(help);
        }

        // Slider takes remaining width minus value badge + reset button
        let slider_w = (ui.available_width() - 80.0).max(70.0);
        ui.spacing_mut().slider_width = slider_w;
        let slider = Slider::new(value, range)
            .step_by(step)
            .show_value(false);
        let resp = ui.add(slider);
        if resp.changed() {
            changed = true;
        }
        if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
            committed = true;
        }

        // Monospaced value badge
        Frame::NONE
            .fill(BG_VALUE_BADGE)
            .corner_radius(CornerRadius::same(3))
            .inner_margin(Margin::symmetric(5, 2))
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(44.0, 14.0),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(formatted_val)
                                .size(11.0)
                                .monospace()
                                .color(TEXT_PRIMARY),
                        );
                    },
                );
            });

        // Reset `×` button
        let reset_color = if is_default {
            Color32::from_rgb(76, 76, 76)
        } else {
            Color32::from_rgb(185, 185, 185)
        };
        let reset_btn = ui
            .add_enabled(
                !is_default,
                egui::Button::new(RichText::new("×").size(12.0).strong().color(reset_color))
                    .frame(false)
                    .min_size(egui::vec2(16.0, 16.0)),
            )
            .on_hover_text(format!("Auf Standardwert ({}) zurücksetzen", formatted_def));
        if reset_btn.clicked() {
            *value = default_value;
            changed = true;
            committed = true;
        }
    });

    if let Some(help) = help_text {
        row_resp.response.on_hover_text(help);
    }

    SliderResponse { changed, committed }
}
