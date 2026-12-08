use crate::models::{MotionEasing, ResolutionPreset, SpeedProfile};
use crate::state::AppState;
use crate::ui::slider_row::astro_slider_row;
use crate::ui::theme::{
    labeled_row, section_card, section_title, tab_header, LABEL_WIDTH, TEXT_MUTED,
};
use egui::{ComboBox, DragValue, Frame, Margin, RichText, ScrollArea, Ui};

pub fn show(ui: &mut Ui, state: &mut AppState) {
    ScrollArea::vertical().show(ui, |ui| {
        Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            if tab_header(
                ui,
                "Motion",
                "Alle Motion-Einstellungen auf Standardwerte zurücksetzen",
            ) {
                state.reset_motion_defaults();
            }

            // Output card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Output");

                labeled_row(ui, "Resolution:", |ui| {
                    let prev = state.resolution_preset;
                    ComboBox::from_id_salt("resolution_preset")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.resolution_preset.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for preset in ResolutionPreset::ALL {
                                ui.selectable_value(
                                    &mut state.resolution_preset,
                                    preset,
                                    RichText::new(preset.label()).size(11.0),
                                );
                            }
                        });
                    if state.resolution_preset != prev {
                        state.update_resolution_from_preset();
                    }
                });

                ui.horizontal(|ui| {
                    ui.add_space(LABEL_WIDTH + 8.0);
                    ui.label(
                        RichText::new(format!(
                            "Exported video: {} x {} px. The preview is scaled to fit the window; only the exported video uses this size.",
                            state.output_width, state.output_height
                        ))
                        .size(10.0)
                        .color(TEXT_MUTED),
                    );
                });

                labeled_row(ui, "Size (px):", |ui| {
                    let w_resp = ui.add(
                        DragValue::new(&mut state.output_width)
                            .range(64..=7680)
                            .speed(2),
                    );
                    ui.label(RichText::new("x").size(11.0).color(TEXT_MUTED));
                    let h_resp = ui.add(
                        DragValue::new(&mut state.output_height)
                            .range(64..=4320)
                            .speed(2),
                    );
                    if w_resp.changed() || h_resp.changed() {
                        state.mark_preview_dirty();
                    }
                });

                labeled_row(ui, "Frame rate:", |ui| {
                    ComboBox::from_id_salt("frame_rate")
                        .width(100.0)
                        .selected_text(RichText::new(format!("{} fps", state.frame_rate)).size(11.0))
                        .show_ui(ui, |ui| {
                            for fps in [24u32, 30, 60] {
                                ui.selectable_value(
                                    &mut state.frame_rate,
                                    fps,
                                    RichText::new(format!("{} fps", fps)).size(11.0),
                                );
                            }
                        });
                });

                if astro_slider_row(
                    ui,
                    "Duration (s):",
                    &mut state.duration,
                    2.0..=60.0,
                    0.5,
                    12.0,
                    1,
                    Some("Gesamtdauer des Videos in Sekunden. Beeinflusst die Fluggeschwindigkeit und die Gesamtzahl der generierten Einzelbilder."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }
            });

            // Motion feel card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Motion feel");

                labeled_row(ui, "Easing:", |ui| {
                    ComboBox::from_id_salt("motion_easing")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.easing.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for easing in MotionEasing::ALL {
                                if ui
                                    .selectable_value(
                                        &mut state.easing,
                                        easing,
                                        RichText::new(easing.label()).size(11.0),
                                    )
                                    .changed()
                                {
                                    state.mark_preview_dirty();
                                }
                            }
                        });
                });

                labeled_row(ui, "Speed profile:", |ui| {
                    let prev = state.speed_profile;
                    ComboBox::from_id_salt("speed_profile")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.speed_profile.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for prof in SpeedProfile::ALL {
                                ui.selectable_value(
                                    &mut state.speed_profile,
                                    prof,
                                    RichText::new(prof.label()).size(11.0),
                                );
                            }
                        });
                    if state.speed_profile != prev {
                        state.apply_speed_profile();
                    }
                });

                if astro_slider_row(
                    ui,
                    "Speed curve:",
                    &mut state.speed_curve,
                    -100.0..=100.0,
                    1.0,
                    -100.0,
                    0,
                    Some("Geschwindigkeitsverlauf: Negative Werte (-100 bis -1) starten zügig und gleiten elegant ins Zielgebiet. Positive Werte beschleunigen kontinuierlich bis zum Ende."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Camera roll (deg):",
                    &mut state.camera_roll,
                    -180.0..=180.0,
                    1.0,
                    0.0,
                    1,
                    Some("Kameradrehung um die Sichtachse in Grad während des Flugs (z. B. -15° bis +15° für eine cineastische Neigung)."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Drift (% width):",
                    &mut state.drift,
                    -50.0..=50.0,
                    0.5,
                    0.0,
                    1,
                    Some("Seitlicher Kamera-Drift in Prozent der Bildbreite, um eine kurvige, räumlich dynamische Flugbahn zu simulieren."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Drift direction:",
                    &mut state.drift_direction,
                    0.0..=360.0,
                    1.0,
                    0.0,
                    0,
                    Some("Winkelrichtung des Kamera-Drifts in Grad (0° = nach rechts, 90° = nach unten, 180° = nach links, 270° = nach oben)."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }
            });
        });
    });
}
