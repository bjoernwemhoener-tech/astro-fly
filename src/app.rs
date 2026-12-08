use crate::models::ActiveTab;
use crate::state::AppState;
use crate::ui::canvas::CanvasTextures;
use crate::ui::{
    effects_tab, export_tab, framing_tab, input_tab, log_tab, motion_tab, stars_depth_tab, theme,
};
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke};
use std::time::Duration;

pub struct AstroFlyApp {
    state: AppState,
    canvas: CanvasTextures,
}

impl AstroFlyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_astro_theme(&cc.egui_ctx);
        Self {
            state: AppState::new(),
            canvas: CanvasTextures::default(),
        }
    }
}

impl eframe::App for AstroFlyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Poll background worker messages
        let got_events = self.state.poll_background_events();

        // 2. Advance playback animation if playing
        let is_playing = self.state.update_playback();

        if got_events
            || is_playing
            || self.state.is_loading_images
            || self.state.is_analyzing_stars
            || self.state.is_exporting
        {
            let delay = if is_playing {
                Duration::from_millis((1000 / self.state.frame_rate.max(1)) as u64)
            } else {
                Duration::from_millis(50)
            };
            ctx.request_repaint_after(delay);
        }

        // 3. Handle Drag & Drop files anywhere on window
        let dropped_paths: Vec<_> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped_paths.is_empty() {
            self.state.handle_dropped_paths(dropped_paths);
        }

        // 4. Left Sidebar (resizable HSplitView equivalent)
        egui::SidePanel::left("astro_sidebar")
            .resizable(true)
            .default_width(440.0)
            .width_range(380.0..=540.0)
            .frame(Frame::NONE.fill(theme::BG_SIDEBAR))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;

                // Horizontal tab bar
                Frame::NONE
                    .fill(theme::BG_TAB_BAR)
                    .inner_margin(Margin::symmetric(6, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                            for tab in ActiveTab::ALL {
                                let active = self.state.active_tab == tab;
                                let text_color = if active {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgb(166, 166, 166)
                                };
                                let fill = if active {
                                    theme::BG_TAB_ACTIVE
                                } else {
                                    Color32::TRANSPARENT
                                };

                                let mut label = RichText::new(tab.label())
                                    .size(11.0)
                                    .color(text_color);
                                if active {
                                    label = label.strong();
                                }

                                let btn = egui::Button::new(label)
                                    .fill(fill)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(4))
                                    .min_size(egui::vec2(0.0, 24.0));

                                if ui.add(btn).clicked() {
                                    self.state.active_tab = tab;
                                }
                            }
                        });
                    });

                // Divider under tab bar
                let (div_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(div_rect, 0.0, theme::DIVIDER);

                // Active tab content
                match self.state.active_tab {
                    ActiveTab::Input => input_tab::show(ui, &mut self.state),
                    ActiveTab::Framing => framing_tab::show(ui, &mut self.state),
                    ActiveTab::Motion => motion_tab::show(ui, &mut self.state),
                    ActiveTab::StarsDepth => stars_depth_tab::show(ui, &mut self.state),
                    ActiveTab::Effects => effects_tab::show(ui, &mut self.state),
                    ActiveTab::Export => export_tab::show(ui, &mut self.state),
                    ActiveTab::Log => log_tab::show(ui, &mut self.state),
                }
            });

        // 5. Right Main Area: Interactive Framing & 3D Preview Canvas
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(Color32::BLACK))
            .show(ctx, |ui| {
                self.canvas.show(ui, &mut self.state);
            });

        // 6. Subtle overlay while hovering files over the window
        let hovering_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering_files {
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            painter.rect_filled(
                screen,
                0.0,
                Color32::from_rgba_unmultiplied(10, 132, 255, 40),
            );
            painter.rect_stroke(
                screen.shrink(8.0),
                CornerRadius::same(8),
                Stroke::new(2.0_f32, theme::ACCENT_BLUE),
                egui::StrokeKind::Inside,
            );
            painter.text(
                screen.center(),
                egui::Align2::CENTER_CENTER,
                "Starless- oder Stars-Only-Bild hier ablegen",
                egui::FontId::proportional(18.0),
                Color32::WHITE,
            );
        }
    }
}
