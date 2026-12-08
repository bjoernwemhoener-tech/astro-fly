use crate::state::AppState;
use crate::ui::slider_row::astro_slider_row;
use crate::ui::theme::{
    section_card, section_title, sub_card, tab_header, BG_INPUT_CARD, BG_TAB_BAR, COLOR_GREEN,
    COLOR_YELLOW, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Ui};
use std::path::PathBuf;

pub fn show(ui: &mut Ui, state: &mut AppState) {
    ScrollArea::vertical().show(ui, |ui| {
        Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            if tab_header(
                ui,
                "Input images",
                "Helligkeitseinstellungen dieses Reiters auf Standardwerte zurücksetzen",
            ) {
                state.reset_input_defaults();
            }

            ui.label(
                RichText::new(
                    "Astro Fly benötigt ein Starless-Bild und ein passendes Stars-Only-Bild gleicher Größe (beide fertig gestreckt). Unterstützte Formate: FITS, TIFF (16/32-bit), JPEG, PNG.",
                )
                .size(11.0)
                .color(TEXT_MUTED),
            );

            if state.is_loading_images {
                sub_card(Color32::from_rgb(46, 46, 46)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        let msg = if state.loading_progress_message.is_empty() {
                            "Lade und verarbeite Bilddaten..."
                        } else {
                            &state.loading_progress_message
                        };
                        ui.label(RichText::new(msg).size(11.0).strong().color(COLOR_YELLOW));
                    });
                });
            }

            ui.separator();

            image_input_card(
                ui,
                "Starless-Bild (Nebel / Galaxie ohne Sterne)",
                true,
                state,
            );

            image_input_card(
                ui,
                "Stars-Only-Bild (isolierte Sterne auf schwarzem Grund)",
                false,
                state,
            );

            // Brightness sliders
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Helligkeitsanpassung (Bildabstimmung)");

                if astro_slider_row(
                    ui,
                    "Nebel-Helligkeit:",
                    &mut state.nebula_brightness,
                    0.1..=3.0,
                    0.05,
                    1.00,
                    2,
                    Some("Passt die Grundhelligkeit des Nebel-/Galaxien-Hintergrundbildes an (z. B. aufhellen bei zu dunklem Bild oder abdunkeln für höheren Kontrast)."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Sterne-Helligkeit:",
                    &mut state.stars_brightness,
                    0.1..=3.0,
                    0.05,
                    1.00,
                    2,
                    Some("Skaliert die Helligkeit und Leuchtkraft aller extrahierten Sterne im 3D-Flug."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }
            });

            ui.separator();

            // Stats & Memory
            sub_card(BG_TAB_BAR).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.label(
                    RichText::new("Bilddetails & Speicher")
                        .size(12.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );

                if state.image_width > 0 {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Auflösung:").size(11.0).color(TEXT_MUTED));
                        ui.label(
                            RichText::new(format!("{} x {} px", state.image_width, state.image_height))
                                .size(11.0)
                                .monospace()
                                .color(TEXT_PRIMARY),
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Erkannte Sterne:").size(11.0).color(TEXT_MUTED));
                        if state.is_analyzing_stars {
                            ui.spinner();
                            ui.label(RichText::new("Analysiere...").size(11.0).color(COLOR_YELLOW));
                        } else {
                            ui.label(
                                RichText::new(format!("{} Sterne", state.extracted_stars.len()))
                                    .size(11.0)
                                    .monospace()
                                    .color(COLOR_GREEN),
                            );
                        }
                    });

                    let est_mb = (state.image_width as f64 * state.image_height as f64 * 4.0)
                        / 1024.0
                        / 1024.0
                        * 4.0
                        + 350.0;
                    ui.label(
                        RichText::new(format!(
                            "Geschätzter Arbeitsspeicher: ~{:.2} GB",
                            est_mb / 1024.0
                        ))
                        .size(11.0)
                        .color(TEXT_MUTED),
                    );
                } else {
                    ui.label(
                        RichText::new(
                            "Noch keine Bilder geladen. Ziehe beide Dateien hierher oder klicke auf 'Auswählen…'.",
                        )
                        .size(11.0)
                        .color(TEXT_DIM),
                    );
                }
            });

            if state.stars_image.is_some() {
                if ui
                    .add_enabled(
                        !state.is_analyzing_stars,
                        egui::Button::new(RichText::new("Sterne erneut analysieren").size(11.0)),
                    )
                    .clicked()
                {
                    state.reanalyze_stars();
                }
            }
        });
    });
}

fn image_input_card(
    ui: &mut Ui,
    title: &str,
    is_starless: bool,
    state: &mut AppState,
) {
    let mut selected_file: Option<PathBuf> = None;
    let path = if is_starless {
        state.starless_path.as_ref()
    } else {
        state.stars_path.as_ref()
    };

    sub_card(BG_INPUT_CARD).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(RichText::new(title).size(11.0).strong().color(TEXT_SECONDARY));

        ui.horizontal(|ui| {
            let file_label = path
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("Keine Datei ausgewählt");
            let text_color = if path.is_some() {
                TEXT_PRIMARY
            } else {
                TEXT_DIM
            };

            let box_w = (ui.available_width() - 95.0).max(100.0);
            Frame::NONE
                .fill(BG_TAB_BAR)
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(box_w);
                    ui.add(
                        egui::Label::new(RichText::new(file_label).size(11.0).color(text_color))
                            .truncate(),
                    );
                });

            if ui
                .add_enabled(
                    !state.is_loading_images,
                    egui::Button::new(RichText::new("Auswählen…").size(11.0)),
                )
                .clicked()
            {
                selected_file = rfd::FileDialog::new()
                    .set_title(title)
                    .add_filter(
                        "Astro-Bilder (FITS, TIFF, PNG, JPEG)",
                        &["fits", "fit", "fts", "tif", "tiff", "png", "jpg", "jpeg"],
                    )
                    .pick_file();
            }
        });
    });

    if let Some(p) = selected_file {
        if is_starless {
            state.load_images(Some(p), None);
        } else {
            state.load_images(None, Some(p));
        }
    }
}
