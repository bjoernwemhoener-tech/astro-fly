use crate::image_loader;
use crate::models::{ActiveTab, EndViewMode, PreviewMode, StartViewMode};
use crate::state::AppState;
use crate::ui::theme::{
    BG_BAR, BG_TAB_BAR, COLOR_CYAN, COLOR_GREEN, COLOR_ORANGE, COLOR_YELLOW, DIVIDER, TEXT_DIM,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{
    Align2, Color32, ColorImage, ComboBox, CornerRadius, FontId, Frame, Margin, Pos2, Rect,
    RichText, Sense, Slider, Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};

pub struct CanvasTextures {
    framing_tex: Option<TextureHandle>,
    preview_tex: Option<TextureHandle>,
    last_preview_dims: (u32, u32),
}

impl Default for CanvasTextures {
    fn default() -> Self {
        Self {
            framing_tex: None,
            preview_tex: None,
            last_preview_dims: (0, 0),
        }
    }
}

impl CanvasTextures {
    pub fn show(&mut self, ui: &mut Ui, state: &mut AppState) {
        let total_rect = ui.available_rect_before_wrap();
        let legend_h = 28.0;
        let playback_h = 64.0;
        let canvas_h = (total_rect.height() - legend_h - playback_h - 2.0).max(160.0);

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            // 1. Main Canvas Area
            let (canvas_rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), canvas_h), Sense::click_and_drag());
            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, 0.0, Color32::BLACK);

            match state.preview_mode {
                PreviewMode::RenderPreview => {
                    self.render_preview_canvas(ui, &painter, canvas_rect, state);
                }
                PreviewMode::Framing => {
                    self.render_framing_canvas(ui, &painter, canvas_rect, &response, state);
                }
            }

            // Loading overlay
            if state.is_loading_images {
                painter.rect_filled(
                    canvas_rect,
                    0.0,
                    Color32::from_rgba_unmultiplied(0, 0, 0, 170),
                );
                let box_rect = Rect::from_center_size(canvas_rect.center(), Vec2::new(360.0, 105.0));
                painter.rect_filled(
                    box_rect,
                    CornerRadius::same(10),
                    Color32::from_rgba_unmultiplied(38, 38, 38, 240),
                );
                let msg = if state.loading_progress_message.is_empty() {
                    "Lade und verarbeite Bilddaten..."
                } else {
                    &state.loading_progress_message
                };
                painter.text(
                    box_rect.center() - Vec2::new(0.0, 12.0),
                    Align2::CENTER_CENTER,
                    msg,
                    FontId::proportional(13.0),
                    Color32::WHITE,
                );
                painter.text(
                    box_rect.center() + Vec2::new(0.0, 14.0),
                    Align2::CENTER_CENTER,
                    "Große FITS- und TIFF-Dateien werden im Hintergrund verarbeitet.",
                    FontId::proportional(11.0),
                    Color32::from_rgb(180, 180, 180),
                );
            }

            // Divider
            draw_divider(ui);

            // 2. Legend bar
            Frame::NONE
                .fill(BG_TAB_BAR)
                .inner_margin(Margin::symmetric(14, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        legend_dot(ui, COLOR_GREEN, "Green: start view");
                        legend_dot(ui, COLOR_ORANGE, "Orange: end view");
                        legend_dot(ui, COLOR_YELLOW, "Yellow target: focal point");

                        if state.camera_roll.abs() > 0.01 {
                            ui.label(
                                RichText::new(format!("↻ Roll: {:.1}°", state.camera_roll))
                                    .size(11.0)
                                    .strong()
                                    .color(COLOR_ORANGE),
                            );
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new("Drag: end view  •  Shift+drag: start view")
                                    .size(10.0)
                                    .color(TEXT_DIM),
                            );
                        });
                    });
                });

            draw_divider(ui);

            // 3. Playback bar
            self.show_playback_bar(ui, state);
        });
    }

    fn render_framing_canvas(
        &mut self,
        ui: &mut Ui,
        painter: &egui::Painter,
        canvas_rect: Rect,
        response: &egui::Response,
        state: &mut AppState,
    ) {
        let bg_img = state
            .starless_image
            .as_ref()
            .or(state.stars_image.as_ref())
            .cloned();

        let Some(bg) = bg_img else {
            show_placeholder(ui, canvas_rect, state);
            return;
        };

        if state.framing_texture_dirty || self.framing_tex.is_none() {
            let color_img = ColorImage::from_rgba_unmultiplied(
                [bg.width as usize, bg.height as usize],
                &bg.pixels,
            );
            self.framing_tex = Some(ui.ctx().load_texture(
                "framing_bg",
                color_img,
                TextureOptions::LINEAR,
            ));
            state.framing_texture_dirty = false;
        }

        let img_w = bg.width as f32;
        let img_h = bg.height as f32;
        let view_w = canvas_rect.width().max(1.0);
        let view_h = canvas_rect.height().max(1.0);
        let view_aspect = view_w / view_h;
        let img_aspect = img_w / img_h.max(1.0);

        let (draw_w, draw_h) = if img_aspect > view_aspect {
            (view_w, view_w / img_aspect)
        } else {
            (view_h * img_aspect, view_h)
        };

        let origin_x = canvas_rect.left() + (view_w - draw_w) * 0.5;
        let origin_y = canvas_rect.top() + (view_h - draw_h) * 0.5;
        let img_rect = Rect::from_min_size(Pos2::new(origin_x, origin_y), Vec2::new(draw_w, draw_h));

        if let Some(ref tex) = self.framing_tex {
            painter.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        let cam_aspect = state.output_width as f32 / state.output_height.max(1) as f32;
        let fit_scale = if img_aspect > cam_aspect {
            draw_w
        } else {
            draw_h * cam_aspect
        };

        // 1. Green Start View Rectangle
        let custom_start_w = fit_scale * state.start_width as f32;
        let custom_start_h = custom_start_w / cam_aspect;
        let (start_w, start_h, start_x, start_y) = match state.start_view_mode {
            StartViewMode::FullImage => (
                draw_w,
                draw_h,
                origin_x + draw_w * 0.5,
                origin_y + draw_h * 0.5,
            ),
            StartViewMode::Custom => (
                custom_start_w,
                custom_start_h,
                origin_x + state.start_center[0] as f32 * draw_w,
                origin_y + state.start_center[1] as f32 * draw_h,
            ),
        };

        let start_rect = Rect::from_center_size(Pos2::new(start_x, start_y), Vec2::new(start_w, start_h));
        painter.rect_stroke(
            start_rect,
            0.0,
            Stroke::new(2.0_f32, COLOR_GREEN),
            egui::StrokeKind::Middle,
        );

        if state.start_view_mode == StartViewMode::Custom {
            draw_badge(
                painter,
                Pos2::new(start_x, start_rect.top() + 10.0),
                "START",
                COLOR_GREEN,
            );
            draw_crosshair(painter, Pos2::new(start_x, start_y), 9.0, 12.0, COLOR_GREEN);
        }

        // 2. Orange End View (Camera Target) Rectangle with Camera Roll rotation
        let (end_center_norm, end_zoom) = match state.end_view_mode {
            EndViewMode::FocalPointZoom => (state.focal_point, state.zoom),
            EndViewMode::ZoomToCrop => (state.crop_center, 1.0 / state.crop_width.max(0.1)),
        };

        let end_w = fit_scale / end_zoom.max(0.1) as f32;
        let end_h = end_w / cam_aspect;
        let focal_x = origin_x + end_center_norm[0] as f32 * draw_w;
        let focal_y = origin_y + end_center_norm[1] as f32 * draw_h;
        let focal_pos = Pos2::new(focal_x, focal_y);

        let roll_rad = (state.camera_roll as f32).to_radians();
        draw_rotated_rect(
            painter,
            focal_pos,
            Vec2::new(end_w, end_h),
            roll_rad,
            Stroke::new(2.0_f32, COLOR_ORANGE),
        );

        // Label at rotated TOP edge of orange frame
        let top_local = Vec2::new(0.0, -end_h * 0.5 + 11.0);
        let top_rot = rotate_vec(top_local, roll_rad);
        let end_label = if state.camera_roll.abs() > 0.01 {
            format!("▲ END (TOP) {:.0}°", state.camera_roll)
        } else {
            "▲ END (TOP)".to_string()
        };
        draw_badge(painter, focal_pos + top_rot, &end_label, COLOR_ORANGE);

        // 3. Yellow Target Crosshair at Focal Point
        draw_crosshair(painter, focal_pos, 11.0, 16.0, COLOR_YELLOW);

        // Interactive Drag & Shift+Drag handling
        if response.dragged() || response.clicked() {
            if let Some(pointer_pos) = response.interact_pointer_pos() {
                let rel_x = ((pointer_pos.x - origin_x) / draw_w).clamp(0.0, 1.0) as f64;
                let rel_y = ((pointer_pos.y - origin_y) / draw_h).clamp(0.0, 1.0) as f64;
                let shift_held = ui.input(|i| i.modifiers.shift);

                if shift_held {
                    state.start_view_mode = StartViewMode::Custom;
                    state.start_center = [rel_x, rel_y];
                } else {
                    state.focal_point = [rel_x, rel_y];
                    state.crop_center = [rel_x, rel_y];
                }
                state.mark_preview_dirty();
            }
        }
    }

    fn render_preview_canvas(
        &mut self,
        ui: &mut Ui,
        painter: &egui::Painter,
        canvas_rect: Rect,
        state: &mut AppState,
    ) {
        if state.starless_image.is_none() && state.stars_image.is_none() {
            show_placeholder(ui, canvas_rect, state);
            return;
        }

        // Compute preview dimensions maintaining output aspect ratio, capped for smooth real-time playback
        let out_aspect = state.output_width as f32 / state.output_height.max(1) as f32;
        let max_w = canvas_rect.width().clamp(160.0, 1120.0);
        let max_h = canvas_rect.height().clamp(120.0, 760.0);

        let (pw_f, ph_f) = if max_w / max_h > out_aspect {
            (max_h * out_aspect, max_h)
        } else {
            (max_w, max_w / out_aspect)
        };
        let pw = (pw_f.round() as u32).max(64);
        let ph = (ph_f.round() as u32).max(64);

        if state.preview_texture_dirty || self.preview_tex.is_none() || self.last_preview_dims != (pw, ph) {
            if let Some(rgba) = state.render_current_frame(pw, ph) {
                let color_img = ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], &rgba);
                if let Some(ref mut tex) = self.preview_tex {
                    tex.set(color_img, TextureOptions::LINEAR);
                } else {
                    self.preview_tex = Some(ui.ctx().load_texture(
                        "render_preview",
                        color_img,
                        TextureOptions::LINEAR,
                    ));
                }
                self.last_preview_dims = (pw, ph);
            }
            state.preview_texture_dirty = false;
        }

        if let Some(ref tex) = self.preview_tex {
            let view_w = canvas_rect.width();
            let view_h = canvas_rect.height();
            let (draw_w, draw_h) = if view_w / view_h.max(1.0) > out_aspect {
                (view_h * out_aspect, view_h)
            } else {
                (view_w, view_w / out_aspect)
            };
            let dest = Rect::from_center_size(canvas_rect.center(), Vec2::new(draw_w, draw_h));
            painter.image(
                tex.id(),
                dest,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }

    fn show_playback_bar(&mut self, ui: &mut Ui, state: &mut AppState) {
        Frame::NONE
            .fill(BG_BAR)
            .inner_margin(Margin::symmetric(14, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;

                // Top row: Mode picker, Play/Pause, Scrubber, Time counter, Save Full-Res button
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    let prev_mode = state.preview_mode;
                    ComboBox::from_id_salt("preview_mode_picker")
                        .width(120.0)
                        .selected_text(RichText::new(state.preview_mode.label()).size(11.0))
                        .show_ui(ui, |ui| {
                            for mode in PreviewMode::ALL {
                                ui.selectable_value(
                                    &mut state.preview_mode,
                                    mode,
                                    RichText::new(mode.label()).size(11.0),
                                );
                            }
                        });
                    if state.preview_mode != prev_mode {
                        state.mark_preview_dirty();
                    }

                    let play_label = if state.is_playing {
                        "⏸ Pause"
                    } else {
                        "▶ Play preview"
                    };
                    if ui.button(RichText::new(play_label).size(11.0)).clicked() {
                        if state.is_playing {
                            state.is_playing = false;
                        } else {
                            state.preview_mode = PreviewMode::RenderPreview;
                            state.is_playing = true;
                            state.mark_preview_dirty();
                        }
                    }

                    let slider_w = (ui.available_width() - 280.0).max(80.0);
                    ui.spacing_mut().slider_width = slider_w;
                    let slider = Slider::new(&mut state.current_time, 0.0..=1.0).show_value(false);
                    if ui.add(slider).changed() {
                        state.preview_mode = PreviewMode::RenderPreview;
                        state.mark_preview_dirty();
                    }

                    let total_frames = (state.duration * state.frame_rate as f64) as usize;
                    let current_frame_num =
                        (state.current_time * total_frames.saturating_sub(1).max(1) as f64) as usize;
                    let current_sec = state.current_time * state.duration;

                    ui.label(
                        RichText::new(format!(
                            "{} / {} ({:.2} s)",
                            current_frame_num, total_frames, current_sec
                        ))
                        .size(11.0)
                        .monospace()
                        .color(TEXT_SECONDARY),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_save =
                            state.starless_image.is_some() || state.stars_image.is_some();
                        if ui
                            .add_enabled(
                                can_save,
                                egui::Button::new(RichText::new("Save full-res frame…").size(11.0)),
                            )
                            .clicked()
                        {
                            save_current_full_res_frame(state);
                        }
                    });
                });

                // Bottom info line
                let total_frames = (state.duration * state.frame_rate as f64) as usize;
                let start_px = if state.image_width > 0 {
                    state.image_width
                } else {
                    state.output_width
                };
                let end_px = (start_px as f64 / state.zoom.max(0.1)) as u32;

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} x {} px, {} fps, {} frames ({:.2} s)",
                            state.output_width,
                            state.output_height,
                            state.frame_rate,
                            total_frames,
                            state.duration
                        ))
                        .size(10.0)
                        .monospace()
                        .color(TEXT_MUTED),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Total zoom: {:.2}x, start view: {} px wide, end view: {} px wide",
                                state.zoom, start_px, end_px
                            ))
                            .size(10.0)
                            .color(TEXT_MUTED),
                        );
                    });
                });
            });
    }
}

fn show_placeholder(ui: &mut Ui, canvas_rect: Rect, state: &mut AppState) {
    let center_rect = Rect::from_center_size(canvas_rect.center(), Vec2::new(420.0, 140.0));
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(center_rect), |ui| {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(
                RichText::new("✦")
                    .size(34.0)
                    .color(COLOR_CYAN.linear_multiply(0.7)),
            );
            ui.label(
                RichText::new("Astro Fly: Bitte Bilder laden (Starless + Stars)")
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                RichText::new("TIFF (16/32-bit), JPEG, PNG oder FITS werden unterstützt.")
                    .size(12.0)
                    .color(TEXT_DIM),
            );
            if ui
                .button(RichText::new("Bilder im Input-Tab auswählen").size(11.0))
                .clicked()
            {
                state.active_tab = ActiveTab::Input;
            }
        });
    });
}

fn save_current_full_res_frame(state: &mut AppState) {
    let default_name = format!("full_res_frame_{}.png", (state.current_time * 100.0) as u32);
    let Some(path) = rfd::FileDialog::new()
        .set_title("Vollbildframe speichern")
        .set_file_name(&default_name)
        .add_filter("PNG (8-bit)", &["png"])
        .add_filter("TIFF (16-bit)", &["tiff", "tif"])
        .save_file()
    else {
        return;
    };

    let w = state.output_width;
    let h = state.output_height;
    let Some(rgba) = state.render_current_frame(w, h) else {
        state.log("Konnte keinen Frame rendern.");
        return;
    };

    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();

    let res = if ext == "tiff" || ext == "tif" {
        image_loader::save_rgba_as_tiff16(w, h, &rgba, &path)
    } else {
        image_loader::save_rgba_as_png(w, h, &rgba, &path)
    };

    match res {
        Ok(()) => {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("frame")
                .to_string();
            state.log(format!("Vollbildframe gespeichert: {}", name));
        }
        Err(err) => {
            state.log(format!("Fehler beim Speichern des Frames: {}", err));
        }
    }
}

fn draw_divider(ui: &mut Ui) {
    let rect = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover()).0;
    ui.painter().rect_filled(rect, 0.0, DIVIDER);
}

fn legend_dot(ui: &mut Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 4.0, color);
        ui.label(RichText::new(text).size(11.0).color(TEXT_SECONDARY));
    });
}

fn draw_crosshair(painter: &egui::Painter, center: Pos2, circle_r: f32, arm_r: f32, color: Color32) {
    painter.circle_stroke(center, circle_r, Stroke::new(1.5_f32, color));
    painter.circle_filled(center, 2.2, color);
    painter.line_segment(
        [
            Pos2::new(center.x - arm_r, center.y),
            Pos2::new(center.x + arm_r, center.y),
        ],
        Stroke::new(1.5_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(center.x, center.y - arm_r),
            Pos2::new(center.x, center.y + arm_r),
        ],
        Stroke::new(1.5_f32, color),
    );
}

fn rotate_vec(v: Vec2, angle_rad: f32) -> Vec2 {
    let (s, c) = angle_rad.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

fn draw_rotated_rect(
    painter: &egui::Painter,
    center: Pos2,
    size: Vec2,
    angle_rad: f32,
    stroke: Stroke,
) {
    let hw = size.x * 0.5;
    let hh = size.y * 0.5;
    let corners = [
        center + rotate_vec(Vec2::new(-hw, -hh), angle_rad),
        center + rotate_vec(Vec2::new(hw, -hh), angle_rad),
        center + rotate_vec(Vec2::new(hw, hh), angle_rad),
        center + rotate_vec(Vec2::new(-hw, hh), angle_rad),
    ];
    for i in 0..4 {
        painter.line_segment([corners[i], corners[(i + 1) % 4]], stroke);
    }
}

fn draw_badge(painter: &egui::Painter, center: Pos2, text: &str, color: Color32) {
    let galley = painter.layout_no_wrap(text.to_string(), FontId::proportional(9.0), color);
    let pad = Vec2::new(5.0, 2.0);
    let rect = Rect::from_center_size(center, galley.size() + pad * 2.0);
    painter.rect_filled(
        rect,
        CornerRadius::same(3),
        Color32::from_rgba_unmultiplied(0, 0, 0, 205),
    );
    painter.galley(rect.min + pad, galley, color);
}
