use crate::state::AppState;
use crate::ui::slider_row::astro_slider_row;
use crate::ui::theme::{
    section_card, tab_header, LABEL_WIDTH, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{Frame, Margin, RichText, ScrollArea, Ui};

pub fn show(ui: &mut Ui, state: &mut AppState) {
    ScrollArea::vertical().show(ui, |ui| {
        Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            if tab_header(
                ui,
                "Effects",
                "Alle Effekte auf Standardwerte zurücksetzen",
            ) {
                state.reset_effects_defaults();
            }

            ui.label(
                RichText::new("All effects are off by default. Tick an effect to add it to the video.")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );

            // Depth-dependent glow
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                if ui
                    .checkbox(
                        &mut state.glow_enabled,
                        RichText::new("Depth-dependent glow")
                            .size(12.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .changed()
                {
                    state.mark_preview_dirty();
                }

                if state.glow_enabled {
                    if astro_slider_row(
                        ui,
                        "Strength:",
                        &mut state.glow_strength,
                        0.0..=1.0,
                        0.01,
                        0.35,
                        2,
                        Some("Intensität des weichen Leuchthofs um nahe vorbeifliegende Sterne."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    if astro_slider_row(
                        ui,
                        "Size:",
                        &mut state.glow_size,
                        0.1..=3.0,
                        0.05,
                        1.00,
                        2,
                        Some("Radius und Ausdehnung des atmosphärischen Sternenleuchtens."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }
                }
            });

            // Twinkle
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                if ui
                    .checkbox(
                        &mut state.twinkle_enabled,
                        RichText::new("Twinkle")
                            .size(12.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .changed()
                {
                    state.mark_preview_dirty();
                }

                if state.twinkle_enabled {
                    if astro_slider_row(
                        ui,
                        "Amount:",
                        &mut state.twinkle_amount,
                        0.0..=1.0,
                        0.005,
                        0.080,
                        3,
                        Some("Stärke des Sternfunkelns (Helligkeitsmodulation während des Flugs)."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    if astro_slider_row(
                        ui,
                        "Speed:",
                        &mut state.twinkle_speed,
                        0.1..=5.0,
                        0.05,
                        1.00,
                        2,
                        Some("Frequenz und Geschwindigkeit des Funkelns der Sterne."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }
                }
            });

            // Motion blur
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                if ui
                    .checkbox(
                        &mut state.motion_blur_enabled,
                        RichText::new("Motion blur")
                            .size(12.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .changed()
                {
                    state.mark_preview_dirty();
                }

                if state.motion_blur_enabled {
                    if astro_slider_row(
                        ui,
                        "Shutter angle:",
                        &mut state.shutter_angle,
                        0.0..=360.0,
                        10.0,
                        180.0,
                        0,
                        Some("Kamera-Verschlusswinkel für Bewegungsunschärfe (180° entspricht dem klassischen Kinofilm-Look)."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    ui.horizontal(|ui| {
                        ui.add_space(LABEL_WIDTH + 8.0);
                        if ui
                            .checkbox(
                                &mut state.blur_nebula,
                                RichText::new("Also blur the nebula during fast moves")
                                    .size(11.0)
                                    .color(TEXT_SECONDARY),
                            )
                            .changed()
                        {
                            state.mark_preview_dirty();
                        }
                    });
                }
            });

            // Motion trails
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                if ui
                    .checkbox(
                        &mut state.motion_trails_enabled,
                        RichText::new("Motion trails")
                            .size(12.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .changed()
                {
                    state.mark_preview_dirty();
                }

                if state.motion_trails_enabled {
                    if astro_slider_row(
                        ui,
                        "Length (s):",
                        &mut state.trail_length,
                        0.01..=1.0,
                        0.01,
                        0.20,
                        2,
                        Some("Länge der Lichtspuren/Schweife hinter schnell vorbeiziehenden Sternen."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    if astro_slider_row(
                        ui,
                        "Fade-out (s):",
                        &mut state.trail_fade_out,
                        0.01..=2.0,
                        0.05,
                        0.50,
                        2,
                        Some("Ausblendzeit der Bewegungsschweife."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    if astro_slider_row(
                        ui,
                        "Intensity:",
                        &mut state.trail_intensity,
                        0.0..=1.0,
                        0.01,
                        0.20,
                        2,
                        Some("Deckkraft und Leuchtkraft der Bewegungsschweife."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }
                }
            });

            // Vignette
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                if ui
                    .checkbox(
                        &mut state.vignette_enabled,
                        RichText::new("Vignette")
                            .size(12.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .changed()
                {
                    state.mark_preview_dirty();
                }

                if state.vignette_enabled {
                    if astro_slider_row(
                        ui,
                        "Amount:",
                        &mut state.vignette_amount,
                        0.0..=1.0,
                        0.01,
                        0.20,
                        2,
                        Some("Stärke der Randabschattung (Vignette) für einen cineastischen Fokus auf das Bildzentrum."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }

                    if astro_slider_row(
                        ui,
                        "Softness:",
                        &mut state.vignette_softness,
                        0.0..=1.0,
                        0.01,
                        0.30,
                        2,
                        Some("Weichheit des Übergangs der Randabschattung."),
                    )
                    .changed
                    {
                        state.mark_preview_dirty();
                    }
                }
            });
        });
    });
}
