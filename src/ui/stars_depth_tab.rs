use crate::models::StarDepthOrder;
use crate::state::AppState;
use crate::ui::slider_row::astro_slider_row;
use crate::ui::theme::{
    labeled_row, section_card, section_title, tab_header, TEXT_MUTED, TEXT_PRIMARY,
};
use egui::{ComboBox, Frame, Margin, RichText, ScrollArea, Ui};

pub fn show(ui: &mut Ui, state: &mut AppState) {
    let mut should_reanalyze = false;

    ScrollArea::vertical().show(ui, |ui| {
        Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            if tab_header(
                ui,
                "Stars & depth",
                "Alle Sterne- und Tiefen-Einstellungen auf Standardwerte zurücksetzen",
            ) {
                state.reset_stars_depth_defaults();
            }

            // Star extraction card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Star extraction");

                let sens_resp = astro_slider_row(
                    ui,
                    "Sensitivity:",
                    &mut state.star_sensitivity,
                    0.0..=1.0,
                    0.01,
                    0.50,
                    2,
                    Some("Erkennungsempfindlichkeit für Sterne: Höhere Werte erfassen auch schwächste Hintergrundsterne, niedrigere Werte nur prominente Hauptsterne."),
                );
                if sens_resp.committed {
                    should_reanalyze = true;
                }

                let mut max_stars_f = state.max_stars as f64;
                let max_resp = astro_slider_row(
                    ui,
                    "Max stars:",
                    &mut max_stars_f,
                    500.0..=100_000.0,
                    500.0,
                    50_000.0,
                    0,
                    Some("Maximale Anzahl an Sternen, die aus dem Bild extrahiert und in 3D gerendert werden."),
                );
                if max_resp.changed {
                    state.max_stars = max_stars_f.round() as usize;
                }
                if max_resp.committed {
                    should_reanalyze = true;
                }

                ui.horizontal(|ui| {
                    if state.is_analyzing_stars {
                        ui.spinner();
                        ui.label(
                            RichText::new("Analysiere Sterne...")
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    } else if !state.extracted_stars.is_empty() {
                        ui.label(
                            RichText::new(format!("{} Sterne aktiv", state.extracted_stars.len()))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let enabled = state.stars_image.is_some() && !state.is_analyzing_stars;
                        if ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(
                                    RichText::new("✦ Sterne jetzt neu analysieren").size(11.0),
                                ),
                            )
                            .clicked()
                        {
                            should_reanalyze = true;
                        }
                    });
                });
            });

            // Stars in 3D card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Stars in 3D");

                if astro_slider_row(
                    ui,
                    "Star growth:",
                    &mut state.star_growth,
                    0.0..=2.0,
                    0.01,
                    0.30,
                    2,
                    Some("Größenzunahme der Sterne beim Vorbeiflug an der Kamera (erzeugt den räumlichen 3D-Tiefeneffekt)."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Near brightening:",
                    &mut state.near_brightening,
                    0.0..=2.0,
                    0.01,
                    0.60,
                    2,
                    Some("Zunahme der Helligkeit bei Sternen, die nahe an der virtuellen Kameralinse vorbeiziehen."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                labeled_row(ui, "Depth order:", |ui| {
                    let prev = state.star_depth_order;
                    ComboBox::from_id_salt("star_depth_order")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.star_depth_order.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for order in StarDepthOrder::ALL {
                                ui.selectable_value(
                                    &mut state.star_depth_order,
                                    order,
                                    RichText::new(order.label()).size(11.0),
                                );
                            }
                        });
                    if state.star_depth_order != prev {
                        should_reanalyze = true;
                    }
                });
            });

            ui.checkbox(
                &mut state.show_advanced_depth,
                RichText::new("Show advanced depth settings")
                    .size(11.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );

            if state.show_advanced_depth {
                section_card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0;
                    section_title(ui, "Advanced depth");

                    if astro_slider_row(
                        ui,
                        "Nearest star distance:",
                        &mut state.nearest_star_distance,
                        0.01..=1.0,
                        0.01,
                        0.20,
                        2,
                        Some("Mindestabstand der vordersten Sterne zur Startposition der Kamera."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    let spread_resp = astro_slider_row(
                        ui,
                        "Stars spread in depth:",
                        &mut state.stars_spread_in_depth,
                        0.0..=1.0,
                        0.01,
                        0.55,
                        2,
                        Some("Anteil und Verteilung der Sterne entlang der Flugstrecke. Höhere Werte verteilen mehr Sterne gleichmäßig über den gesamten Flug."),
                    );
                    if spread_resp.committed {
                        should_reanalyze = true;
                    }

                    if astro_slider_row(
                        ui,
                        "Background star motion (%):",
                        &mut state.bg_star_motion,
                        0.0..=300.0,
                        5.0,
                        150.0,
                        0,
                        Some("Perspektivische Bewegung der fernen Hintergrundsterne im Verhältnis zum Nebelhintergrund."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    let bias_resp = astro_slider_row(
                        ui,
                        "Brightness bias:",
                        &mut state.brightness_bias,
                        0.0..=2.0,
                        0.01,
                        0.70,
                        2,
                        Some("Gewichtung der Tiefenzuweisung nach Sternhelligkeit (lässt helle Hauptsterne näher oder weiter entfernt starten)."),
                    );
                    if bias_resp.committed {
                        should_reanalyze = true;
                    }

                    if astro_slider_row(
                        ui,
                        "Max growth:",
                        &mut state.max_growth,
                        1.0..=20.0,
                        0.5,
                        7.0,
                        1,
                        Some("Maximal erlaubte Vergrößerung eines Sterns kurz vor dem Vorbeiflug, um übergroße weiße Scheiben zu verhindern."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }
                });
            }
        });
    });

    if should_reanalyze {
        state.reanalyze_stars();
    }
}
