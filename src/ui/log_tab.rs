use crate::state::AppState;
use crate::ui::theme::{BG_BAR, TEXT_DIM, TEXT_PRIMARY};
use egui::{CornerRadius, Frame, Margin, RichText, ScrollArea, Ui};

pub fn show(ui: &mut Ui, state: &mut AppState) {
    Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Activity Log")
                    .size(12.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new("Clear").size(11.0)).clicked() {
                    state.logs.clear();
                }
                if ui.button(RichText::new("Copy").size(11.0)).clicked() {
                    let all_text: String = state
                        .logs
                        .iter()
                        .map(|entry| format!("[{}] {}", entry.formatted_time(), entry.message))
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.ctx().copy_text(all_text);
                }
            });
        });

        let avail = ui.available_size();
        Frame::NONE
            .fill(BG_BAR)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2((avail.x - 20.0).max(100.0), (avail.y - 24.0).max(100.0)));
                let scroll = ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .stick_to_bottom(state.scroll_log_to_bottom);
                scroll.show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for entry in &state.logs {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(
                                RichText::new(entry.formatted_time())
                                    .size(10.0)
                                    .monospace()
                                    .color(TEXT_DIM),
                            );
                            ui.label(
                                RichText::new(&entry.message)
                                    .size(11.0)
                                    .monospace()
                                    .color(TEXT_PRIMARY),
                            );
                        });
                    }
                });
            });
    });
}
