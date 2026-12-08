use crate::models::{ExportQuality, FrameFilesOption, VideoExportFormat};
use crate::state::AppState;
use crate::ui::slider_row::astro_slider_row;
use crate::ui::theme::{
    labeled_row, section_card, section_title, sub_card, tab_header, ACCENT_BLUE, BG_TAB_BAR,
    COLOR_ORANGE, LABEL_WIDTH, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{
    Color32, ComboBox, CornerRadius, Frame, Margin, ProgressBar, RichText, ScrollArea, TextEdit, Ui,
};

pub fn show(ui: &mut Ui, state: &mut AppState) {
    let mut start_render_clicked = false;
    let mut cancel_render_clicked = false;

    ScrollArea::vertical().show(ui, |ui| {
        Frame::NONE.inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;

            if tab_header(
                ui,
                "Export",
                "Alle Export-Einstellungen auf Standardwerte zurücksetzen",
            ) {
                state.reset_export_defaults();
            }

            // Destination card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Destination");

                labeled_row(ui, "Output folder:", |ui| {
                    let path_text = state
                        .output_folder
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "None".to_string());
                    let box_w = (ui.available_width() - 80.0).max(80.0);
                    Frame::NONE
                        .fill(BG_TAB_BAR)
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::same(5))
                        .show(ui, |ui| {
                            ui.set_width(box_w);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(path_text).size(11.0).color(TEXT_PRIMARY),
                                )
                                .truncate(),
                            );
                        });
                    if ui
                        .button(RichText::new("Browse…").size(11.0))
                        .clicked()
                    {
                        let mut dlg = rfd::FileDialog::new().set_title("Zielordner wählen");
                        if let Some(ref cur) = state.output_folder {
                            dlg = dlg.set_directory(cur);
                        }
                        if let Some(folder) = dlg.pick_folder() {
                            state.output_folder = Some(folder);
                        }
                    }
                });

                labeled_row(ui, "File name:", |ui| {
                    ui.add_sized(
                        egui::vec2((ui.available_width() - 4.0).max(120.0), 20.0),
                        TextEdit::singleline(&mut state.file_name).font(egui::FontId::proportional(11.0)),
                    );
                });

                ui.horizontal(|ui| {
                    ui.add_space(LABEL_WIDTH + 8.0);
                    ui.checkbox(
                        &mut state.overwrite_existing,
                        RichText::new("Overwrite existing files")
                            .size(11.0)
                            .color(TEXT_SECONDARY),
                    );
                });
            });

            // Video file card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;

                ui.checkbox(
                    &mut state.export_video_file,
                    RichText::new("Video file")
                        .size(12.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );

                if state.export_video_file {
                    labeled_row(ui, "Format:", |ui| {
                        ComboBox::from_id_salt("export_format")
                            .width((ui.available_width() - 4.0).max(120.0))
                            .selected_text(RichText::new(state.export_format.label()).size(11.0))
                            .show_ui(ui, |ui| {
                                for fmt in VideoExportFormat::ALL {
                                    ui.selectable_value(
                                        &mut state.export_format,
                                        fmt,
                                        RichText::new(fmt.label()).size(11.0),
                                    );
                                }
                            });
                    });

                    labeled_row(ui, "Quality / size:", |ui| {
                        ComboBox::from_id_salt("export_quality")
                            .width((ui.available_width() - 4.0).max(120.0))
                            .selected_text(RichText::new(state.export_quality.label()).size(11.0))
                            .show_ui(ui, |ui| {
                                for q in ExportQuality::ALL {
                                    ui.selectable_value(
                                        &mut state.export_quality,
                                        q,
                                        RichText::new(q.label()).size(11.0),
                                    );
                                }
                            });
                    });

                    let prev_target = state.target_size_mb;
                    astro_slider_row(
                        ui,
                        "Target size (MB):",
                        &mut state.target_size_mb,
                        10.0..=1000.0,
                        10.0,
                        150.0,
                        0,
                        Some("Angestrebte Video-Dateigröße. Passt die durchschnittliche Kodierungs-Bitrate entsprechend an."),
                    );
                    if (state.target_size_mb - prev_target).abs() > 0.01 && state.duration > 0.0 {
                        // Sync bitrate Mbps from target size (MB * 8 / duration)
                        state.bitrate_mbps =
                            ((state.target_size_mb * 8.0) / state.duration).clamp(1.0, 100.0);
                        state.export_quality = ExportQuality::Custom;
                    }

                    astro_slider_row(
                        ui,
                        "Bitrate (Mbit/s):",
                        &mut state.bitrate_mbps,
                        1.0..=100.0,
                        1.0,
                        40.0,
                        1,
                        Some("Feste Video-Bitrate für benutzerdefinierte Kodierungsqualität (höhere Werte bedeuten mehr Details und größere Dateien)."),
                    );
                }
            });

            // Frame files card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                section_title(ui, "Frame files (optional)");

                labeled_row(ui, "Save frames as:", |ui| {
                    ComboBox::from_id_salt("frame_files_option")
                        .width((ui.available_width() - 4.0).max(120.0))
                        .selected_text(RichText::new(state.frame_files_option.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for opt in FrameFilesOption::ALL {
                                ui.selectable_value(
                                    &mut state.frame_files_option,
                                    opt,
                                    RichText::new(opt.label()).size(11.0),
                                );
                            }
                        });
                });
            });

            // Rendering info card
            section_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                section_title(ui, "Rendering");

                labeled_row(ui, "Renderer:", |ui| {
                    let color = if state.ffmpeg_info.path.is_some() {
                        TEXT_PRIMARY
                    } else {
                        COLOR_ORANGE
                    };
                    ui.label(
                        RichText::new(&state.ffmpeg_info.renderer_summary)
                            .size(11.0)
                            .color(color),
                    );
                });

                ui.horizontal(|ui| {
                    ui.add_space(LABEL_WIDTH + 8.0);
                    ui.label(
                        RichText::new(&state.ffmpeg_info.details_line)
                            .size(10.0)
                            .color(TEXT_MUTED),
                    );
                });
            });

            // Summary info
            let total_frames = (state.duration * state.frame_rate as f64) as usize;
            let est_mb = (total_frames as f64
                * state.output_width as f64
                * state.output_height as f64
                * 0.15)
                / 8.0
                / 1024.0
                / 1024.0;
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(
                    RichText::new(format!(
                        "Output: {} x {} px, {} fps, {} frames ({:.2} s)",
                        state.output_width,
                        state.output_height,
                        state.frame_rate,
                        total_frames,
                        state.duration
                    ))
                    .size(11.0)
                    .monospace()
                    .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(format!(
                        "Disk use: video ≈ {:.1} MiB (content dependent)",
                        est_mb.max(5.0)
                    ))
                    .size(11.0)
                    .color(TEXT_MUTED),
                );
            });

            // Render button or progress box
            if state.is_exporting {
                sub_card(BG_TAB_BAR).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Rendering: Frame {} / {} ({}%)",
                                state.current_export_frame,
                                state.total_export_frames,
                                (state.export_progress * 100.0) as u32
                            ))
                            .size(12.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(RichText::new("Cancel").size(11.0)).clicked() {
                                cancel_render_clicked = true;
                            }
                        });
                    });

                    ui.add(
                        ProgressBar::new(state.export_progress as f32)
                            .desired_width(ui.available_width())
                            .animate(true),
                    );
                });
            } else {
                let has_media = state.starless_image.is_some() || state.stars_image.is_some();
                let btn = egui::Button::new(
                    RichText::new("🎬  Render video")
                        .size(13.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(if has_media {
                    ACCENT_BLUE
                } else {
                    Color32::from_rgb(55, 65, 80)
                })
                .corner_radius(CornerRadius::same(6))
                .min_size(egui::vec2(ui.available_width(), 34.0));

                if ui.add_enabled(has_media, btn).clicked() {
                    start_render_clicked = true;
                }
            }
        });
    });

    if start_render_clicked {
        state.start_export();
    }
    if cancel_render_clicked {
        state.cancel_export();
    }
}
