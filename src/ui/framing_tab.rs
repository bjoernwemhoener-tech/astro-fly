use crate::models::{EndViewMode, OutsideImageMode, StartViewMode};
use crate::state::AppState;
use crate::ui::slider_row::astro_slider_row;
use crate::ui::theme::{
    labeled_row, section_card, section_title, tab_header, LABEL_WIDTH, TEXT_SECONDARY,
};
use egui::{ComboBox, Frame, Margin, RichText, ScrollArea, Ui};

pub fn show(ui: &mut Ui, state: &mut AppState) {
    ScrollArea::vertical().show(ui, |ui| {
        Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            if tab_header(
                ui,
                "Framing",
                "Alle Framing-Einstellungen auf Standardwerte zurücksetzen",
            ) {
                state.reset_framing_defaults();
            }

            // Start view card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Start view (first frame)");

                labeled_row(ui, "Start with:", |ui| {
                    ComboBox::from_id_salt("start_view_mode")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.start_view_mode.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for mode in StartViewMode::ALL {
                                if ui
                                    .selectable_value(
                                        &mut state.start_view_mode,
                                        mode,
                                        RichText::new(mode.label()).size(11.0),
                                    )
                                    .changed()
                                {
                                    state.mark_preview_dirty();
                                }
                            }
                        });
                });

                if astro_slider_row(
                    ui,
                    "Start centre X:",
                    &mut state.start_center[0],
                    0.0..=1.0,
                    0.005,
                    0.500,
                    3,
                    Some("Horizontale Bildposition der Start-Kamera (0.0 = ganz links, 0.5 = Bildmitte, 1.0 = ganz rechts). Kann auch mit Shift+Drag auf der Leinwand gesetzt werden."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Start centre Y:",
                    &mut state.start_center[1],
                    0.0..=1.0,
                    0.005,
                    0.500,
                    3,
                    Some("Vertikale Bildposition der Start-Kamera (0.0 = oben, 0.5 = Bildmitte, 1.0 = unten). Kann auch mit Shift+Drag auf der Leinwand gesetzt werden."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Start width:",
                    &mut state.start_width,
                    0.1..=1.0,
                    0.01,
                    0.600,
                    3,
                    Some("Sichtbarer Bildausschnitt zu Beginn des Videos im Verhältnis zur Gesamtbreite des Originals."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Edge softness (%):",
                    &mut state.edge_softness,
                    0.0..=10.0,
                    0.1,
                    2.0,
                    1,
                    Some("Weichheit des Randübergangs, falls die Kamera über den Rand des Bildes hinausfliegt."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                labeled_row(ui, "Outside the image:", |ui| {
                    ComboBox::from_id_salt("outside_image_mode")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.outside_image_mode.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for mode in OutsideImageMode::ALL {
                                if ui
                                    .selectable_value(
                                        &mut state.outside_image_mode,
                                        mode,
                                        RichText::new(mode.label()).size(11.0),
                                    )
                                    .changed()
                                {
                                    state.mark_preview_dirty();
                                }
                            }
                        });
                });
            });

            // End view card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "End view (camera target)");

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    if ui
                        .radio_value(
                            &mut state.end_view_mode,
                            EndViewMode::FocalPointZoom,
                            RichText::new(EndViewMode::FocalPointZoom.label()).size(11.0),
                        )
                        .changed()
                    {
                        state.mark_preview_dirty();
                    }
                    if ui
                        .radio_value(
                            &mut state.end_view_mode,
                            EndViewMode::ZoomToCrop,
                            RichText::new(EndViewMode::ZoomToCrop.label()).size(11.0),
                        )
                        .changed()
                    {
                        state.mark_preview_dirty();
                    }
                });

                if astro_slider_row(
                    ui,
                    "Focal point X:",
                    &mut state.focal_point[0],
                    0.0..=1.0,
                    0.005,
                    0.500,
                    3,
                    Some("Horizontale Zielposition der Kamera am Ende des Flugs (Flugziel im Nebel). Kann durch Ziehen auf der Leinwand positioniert werden."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Focal point Y:",
                    &mut state.focal_point[1],
                    0.0..=1.0,
                    0.005,
                    0.500,
                    3,
                    Some("Vertikale Zielposition der Kamera am Ende des Flugs (Flugziel im Nebel). Kann durch Ziehen auf der Leinwand positioniert werden."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Zoom:",
                    &mut state.zoom,
                    1.0..=10.0,
                    0.05,
                    2.50,
                    2,
                    Some("Vergrößerungsfaktor am Ende des Videos (z. B. 2.50x fliegt 2,5-mal näher an das Nebelzentrum heran)."),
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
                    Some("Kameradrehung um die Sichtachse in Grad. Wird direkt auf der Framing-Leinwand als rotierter orangefarbener Rahmen mit Orientierungspfeil visualisiert."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Crop centre X:",
                    &mut state.crop_center[0],
                    0.0..=1.0,
                    0.005,
                    0.500,
                    3,
                    Some("Horizontale Position des gewünschten Zielausschnitts (End-Frame)."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Crop centre Y:",
                    &mut state.crop_center[1],
                    0.0..=1.0,
                    0.005,
                    0.500,
                    3,
                    Some("Vertikale Position des gewünschten Zielausschnitts (End-Frame)."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                if astro_slider_row(
                    ui,
                    "Crop width:",
                    &mut state.crop_width,
                    0.1..=1.0,
                    0.01,
                    0.400,
                    3,
                    Some("Breite des finalen Bildausschnitts am Ende der Reise relativ zur Bildgröße."),
                )
                .changed
                {
                    state.mark_preview_dirty();
                }

                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    let _ = LABEL_WIDTH;
                    if ui
                        .checkbox(
                            &mut state.auto_constrain_framing,
                            RichText::new("Auto-constrain framing to stay inside the image")
                                .size(11.0)
                                .color(TEXT_SECONDARY),
                        )
                        .changed()
                    {
                        state.mark_preview_dirty();
                    }
                });
            });
        });
    });
}
