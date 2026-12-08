use crate::image_loader;
use crate::models::{
    ActiveTab, EndViewMode, ExportQuality, ExtractedStar, FrameFilesOption, LogEntry,
    MotionEasing, OutsideImageMode, PreviewMode, ResolutionPreset, RgbaImage, SpeedProfile,
    StarDepthOrder, StartViewMode, VideoExportFormat,
};
use crate::star_engine::{self, RenderParams};
use crate::video_exporter::{self, ExportJobConfig, FfmpegInfo};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

pub enum BackgroundEvent {
    LoadingMessage(String),
    StarlessLoaded {
        path: PathBuf,
        result: Result<RgbaImage, String>,
    },
    StarsLoaded {
        path: PathBuf,
        result: Result<RgbaImage, String>,
    },
    LoadingDone,
    StarsAnalyzed {
        generation: u64,
        stars: Vec<ExtractedStar>,
    },
    ExportProgress {
        progress: f64,
        current: usize,
        total: usize,
    },
    ExportFinished {
        result: Result<PathBuf, String>,
    },
}

pub struct AppState {
    pub active_tab: ActiveTab,

    // Input
    pub starless_path: Option<PathBuf>,
    pub stars_path: Option<PathBuf>,
    pub starless_image: Option<Arc<RgbaImage>>,
    pub stars_image: Option<Arc<RgbaImage>>,
    pub image_width: u32,
    pub image_height: u32,
    pub is_loading_images: bool,
    pub loading_progress_message: String,
    pub is_analyzing_stars: bool,
    pub extracted_stars: Arc<Vec<ExtractedStar>>,
    star_analysis_generation: u64,

    // Brightness
    pub nebula_brightness: f64,
    pub stars_brightness: f64,

    // Framing
    pub start_view_mode: StartViewMode,
    pub start_center: [f64; 2],
    pub start_width: f64,
    pub edge_softness: f64,
    pub outside_image_mode: OutsideImageMode,

    pub end_view_mode: EndViewMode,
    pub focal_point: [f64; 2],
    pub zoom: f64,
    pub crop_center: [f64; 2],
    pub crop_width: f64,
    pub auto_constrain_framing: bool,

    // Motion
    pub resolution_preset: ResolutionPreset,
    pub output_width: u32,
    pub output_height: u32,
    pub frame_rate: u32,
    pub duration: f64,

    pub easing: MotionEasing,
    pub speed_profile: SpeedProfile,
    pub speed_curve: f64,
    pub camera_roll: f64,
    pub drift: f64,
    pub drift_direction: f64,

    // Stars & Depth
    pub star_sensitivity: f64,
    pub max_stars: usize,
    pub star_growth: f64,
    pub near_brightening: f64,
    pub star_depth_order: StarDepthOrder,
    pub show_advanced_depth: bool,

    pub nearest_star_distance: f64,
    pub stars_spread_in_depth: f64,
    pub bg_star_motion: f64,
    pub brightness_bias: f64,
    pub max_growth: f64,

    // Effects
    pub glow_enabled: bool,
    pub glow_strength: f64,
    pub glow_size: f64,

    pub twinkle_enabled: bool,
    pub twinkle_amount: f64,
    pub twinkle_speed: f64,

    pub motion_blur_enabled: bool,
    pub shutter_angle: f64,
    pub blur_nebula: bool,

    pub motion_trails_enabled: bool,
    pub trail_length: f64,
    pub trail_fade_out: f64,
    pub trail_intensity: f64,

    pub vignette_enabled: bool,
    pub vignette_amount: f64,
    pub vignette_softness: f64,

    // Export
    pub output_folder: Option<PathBuf>,
    pub file_name: String,
    pub overwrite_existing: bool,
    pub export_video_file: bool,
    pub export_format: VideoExportFormat,
    pub export_quality: ExportQuality,
    pub target_size_mb: f64,
    pub bitrate_mbps: f64,
    pub frame_files_option: FrameFilesOption,
    pub ffmpeg_info: FfmpegInfo,

    pub is_exporting: bool,
    pub export_progress: f64,
    pub current_export_frame: usize,
    pub total_export_frames: usize,
    export_cancel: Arc<AtomicBool>,

    // Preview & Playback
    pub current_time: f64,
    pub is_playing: bool,
    pub last_playback_tick: Option<Instant>,
    pub preview_mode: PreviewMode,

    // Texture invalidation flags
    pub framing_texture_dirty: bool,
    pub preview_texture_dirty: bool,

    // Logs
    pub logs: Vec<LogEntry>,
    pub scroll_log_to_bottom: bool,

    // Background worker channel
    tx: Sender<BackgroundEvent>,
    rx: Receiver<BackgroundEvent>,
}

impl AppState {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let default_folder = directories::UserDirs::new()
            .and_then(|u| u.video_dir().map(|p| p.to_path_buf()))
            .or_else(|| directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()));

        let ffmpeg_info = video_exporter::detect_ffmpeg();
        let mut logs = vec![LogEntry::new(
            "Astro Fly bereit. Bitte Starless- und Stars-Only-Bilder laden.",
        )];
        if ffmpeg_info.path.is_some() {
            logs.push(LogEntry::new(format!(
                "Video-Engine erkannt: {}",
                ffmpeg_info.version_line
            )));
        } else {
            logs.push(LogEntry::new(
                "Hinweis: FFmpeg nicht gefunden. Einzelbild-Export (PNG/TIFF) ist aktiv; für MP4/MOV bitte FFmpeg installieren.",
            ));
        }

        Self {
            active_tab: ActiveTab::Framing,

            starless_path: None,
            stars_path: None,
            starless_image: None,
            stars_image: None,
            image_width: 0,
            image_height: 0,
            is_loading_images: false,
            loading_progress_message: String::new(),
            is_analyzing_stars: false,
            extracted_stars: Arc::new(Vec::new()),
            star_analysis_generation: 0,

            nebula_brightness: 1.00,
            stars_brightness: 1.00,

            start_view_mode: StartViewMode::FullImage,
            start_center: [0.5, 0.5],
            start_width: 0.60,
            edge_softness: 2.0,
            outside_image_mode: OutsideImageMode::BackgroundColor,

            end_view_mode: EndViewMode::FocalPointZoom,
            focal_point: [0.5, 0.5],
            zoom: 2.50,
            crop_center: [0.5, 0.5],
            crop_width: 0.40,
            auto_constrain_framing: true,

            resolution_preset: ResolutionPreset::Match1920,
            output_width: 1920,
            output_height: 1350,
            frame_rate: 30,
            duration: 12.0,

            easing: MotionEasing::Cinematic,
            speed_profile: SpeedProfile::FastArrival,
            speed_curve: -100.0,
            camera_roll: 0.0,
            drift: 0.0,
            drift_direction: 0.0,

            star_sensitivity: 0.50,
            max_stars: 50_000,
            star_growth: 0.30,
            near_brightening: 0.60,
            star_depth_order: StarDepthOrder::Random,
            show_advanced_depth: true,

            nearest_star_distance: 0.20,
            stars_spread_in_depth: 0.55,
            bg_star_motion: 150.0,
            brightness_bias: 0.70,
            max_growth: 7.0,

            glow_enabled: false,
            glow_strength: 0.35,
            glow_size: 1.00,

            twinkle_enabled: false,
            twinkle_amount: 0.08,
            twinkle_speed: 1.00,

            motion_blur_enabled: false,
            shutter_angle: 180.0,
            blur_nebula: true,

            motion_trails_enabled: false,
            trail_length: 0.20,
            trail_fade_out: 0.50,
            trail_intensity: 0.20,

            vignette_enabled: false,
            vignette_amount: 0.20,
            vignette_softness: 0.30,

            output_folder: default_folder,
            file_name: "AstroFly_Flight".to_string(),
            overwrite_existing: true,
            export_video_file: true,
            export_format: VideoExportFormat::Mp4H264,
            export_quality: ExportQuality::High,
            target_size_mb: 150.0,
            bitrate_mbps: 40.0,
            frame_files_option: FrameFilesOption::None,
            ffmpeg_info,

            is_exporting: false,
            export_progress: 0.0,
            current_export_frame: 0,
            total_export_frames: 0,
            export_cancel: Arc::new(AtomicBool::new(false)),

            current_time: 0.0,
            is_playing: false,
            last_playback_tick: None,
            preview_mode: PreviewMode::Framing,

            framing_texture_dirty: true,
            preview_texture_dirty: true,

            logs,
            scroll_log_to_bottom: true,

            tx,
            rx,
        }
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        self.logs.push(LogEntry::new(msg));
        self.scroll_log_to_bottom = true;
    }

    pub fn mark_preview_dirty(&mut self) {
        self.preview_texture_dirty = true;
    }

    pub fn update_resolution_from_preset(&mut self) {
        if self.image_width == 0 || self.image_height == 0 {
            match self.resolution_preset {
                ResolutionPreset::Uhd4K => {
                    self.output_width = 3840;
                    self.output_height = 2160;
                }
                _ => {
                    self.output_width = 1920;
                    self.output_height = 1080;
                }
            }
            return;
        }

        let aspect = self.image_width as f64 / self.image_height as f64;
        let (mut w, mut h) = match self.resolution_preset {
            ResolutionPreset::Match1920 => {
                if aspect >= 1.0 {
                    (1920u32, (1920.0 / aspect) as u32)
                } else {
                    ((1920.0 * aspect) as u32, 1920u32)
                }
            }
            ResolutionPreset::Match2560 => {
                if aspect >= 1.0 {
                    (2560u32, (2560.0 / aspect) as u32)
                } else {
                    ((2560.0 * aspect) as u32, 2560u32)
                }
            }
            ResolutionPreset::Match3840 => {
                if aspect >= 1.0 {
                    (3840u32, (3840.0 / aspect) as u32)
                } else {
                    ((3840.0 * aspect) as u32, 3840u32)
                }
            }
            ResolutionPreset::Hd1080 => (1920, 1080),
            ResolutionPreset::Uhd4K => (3840, 2160),
        };

        if w % 2 != 0 {
            w += 1;
        }
        if h % 2 != 0 {
            h += 1;
        }
        self.output_width = w.max(64);
        self.output_height = h.max(64);
        self.mark_preview_dirty();
    }

    pub fn load_images(&mut self, starless: Option<PathBuf>, stars: Option<PathBuf>) {
        if let Some(ref p) = starless {
            self.starless_path = Some(p.clone());
        }
        if let Some(ref p) = stars {
            self.stars_path = Some(p.clone());
        }

        let s_path = self.starless_path.clone();
        let st_path = self.stars_path.clone();

        let needs_starless = starless.is_some() || (s_path.is_some() && self.starless_image.is_none());
        let needs_stars = stars.is_some() || (st_path.is_some() && self.stars_image.is_none());

        if !needs_starless && !needs_stars {
            return;
        }

        self.is_loading_images = true;
        self.loading_progress_message = "Lade Bilddateien...".to_string();

        if needs_starless {
            if let Some(ref p) = s_path {
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Starless")
                    .to_string();
                self.log(format!("Importiere Starless-Bild: {}...", name));
            }
        }
        if needs_stars {
            if let Some(ref p) = st_path {
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Stars-Only")
                    .to_string();
                self.log(format!("Importiere Stars-Only-Bild: {}...", name));
            }
        }

        let tx = self.tx.clone();
        std::thread::spawn(move || {
            if needs_starless {
                if let Some(path) = s_path {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    let _ = tx.send(BackgroundEvent::LoadingMessage(format!(
                        "Lade Nebelbild ({})...",
                        name
                    )));
                    let result = image_loader::load_image(&path);
                    let _ = tx.send(BackgroundEvent::StarlessLoaded { path, result });
                }
            }
            if needs_stars {
                if let Some(path) = st_path {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    let _ = tx.send(BackgroundEvent::LoadingMessage(format!(
                        "Lade Sternbild ({})...",
                        name
                    )));
                    let result = image_loader::load_image(&path);
                    let _ = tx.send(BackgroundEvent::StarsLoaded { path, result });
                }
            }
            let _ = tx.send(BackgroundEvent::LoadingDone);
        });
    }

    pub fn reanalyze_stars(&mut self) {
        let Some(stars_img) = self.stars_image.clone() else {
            return;
        };

        self.star_analysis_generation += 1;
        let gen = self.star_analysis_generation;
        self.is_analyzing_stars = true;

        let sens = self.star_sensitivity;
        let max_st = self.max_stars;
        let order = self.star_depth_order;
        let spread = self.stars_spread_in_depth;
        let bias = self.brightness_bias;

        self.log(format!(
            "Star-Analyse gestartet (Sensitivität: {:.2}, Max: {})...",
            sens, max_st
        ));

        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let extracted =
                star_engine::extract_stars(&stars_img, sens, max_st, order, spread, bias);
            let _ = tx.send(BackgroundEvent::StarsAnalyzed {
                generation: gen,
                stars: extracted,
            });
        });
    }

    pub fn build_render_params(&self, width: u32, height: u32) -> RenderParams {
        RenderParams {
            output_width: width.max(2),
            output_height: height.max(2),
            fps: self.frame_rate,
            duration: self.duration,
            nebula_brightness: self.nebula_brightness,
            stars_brightness: self.stars_brightness,
            start_view_mode: self.start_view_mode,
            start_center: self.start_center,
            start_width: self.start_width,
            edge_softness: self.edge_softness,
            outside_image_mode: self.outside_image_mode,
            end_view_mode: self.end_view_mode,
            focal_point: self.focal_point,
            target_zoom: self.zoom,
            crop_center: self.crop_center,
            crop_width: self.crop_width,
            auto_constrain_framing: self.auto_constrain_framing,
            easing: self.easing,
            speed_curve: self.speed_curve,
            camera_roll_deg: self.camera_roll,
            drift_percent: self.drift,
            drift_direction_deg: self.drift_direction,
            star_growth: self.star_growth,
            near_brightening: self.near_brightening,
            nearest_star_dist: self.nearest_star_distance,
            stars_spread_in_depth: self.stars_spread_in_depth,
            bg_star_motion_percent: self.bg_star_motion,
            max_growth: self.max_growth,
            glow_enabled: self.glow_enabled,
            glow_strength: self.glow_strength,
            glow_size: self.glow_size,
            twinkle_enabled: self.twinkle_enabled,
            twinkle_amount: self.twinkle_amount,
            twinkle_speed: self.twinkle_speed,
            motion_blur_enabled: self.motion_blur_enabled,
            shutter_angle: self.shutter_angle,
            blur_nebula: self.blur_nebula,
            motion_trails_enabled: self.motion_trails_enabled,
            motion_trail_length: self.trail_length,
            motion_trail_fade: self.trail_fade_out,
            motion_trail_intensity: self.trail_intensity,
            vignette_enabled: self.vignette_enabled,
            vignette_amount: self.vignette_amount,
            vignette_softness: self.vignette_softness,
        }
    }

    pub fn render_current_frame(&self, width: u32, height: u32) -> Option<Vec<u8>> {
        if self.starless_image.is_none() && self.extracted_stars.is_empty() {
            return None;
        }
        let params = self.build_render_params(width, height);
        star_engine::render_frame(
            self.current_time,
            self.starless_image.as_deref(),
            &self.extracted_stars,
            &params,
        )
    }

    pub fn start_export(&mut self) {
        let Some(folder) = self.output_folder.clone() else {
            self.log("Export abgebrochen: Kein Zielordner gewählt.");
            return;
        };

        let total_frames = (self.duration * self.frame_rate as f64) as usize;
        let out_file = folder.join(format!(
            "{}.{}",
            self.file_name.trim(),
            self.export_format.extension()
        ));

        self.is_exporting = true;
        self.export_progress = 0.0;
        self.current_export_frame = 0;
        self.total_export_frames = total_frames;
        self.export_cancel = Arc::new(AtomicBool::new(false));
        let cancel_flag = self.export_cancel.clone();

        self.log(format!(
            "Video-Export gestartet: {} ({} Frames)",
            out_file.display(),
            total_frames
        ));

        let config = ExportJobConfig {
            output_folder: folder,
            file_name: self.file_name.clone(),
            overwrite_existing: self.overwrite_existing,
            export_video_file: self.export_video_file,
            format: self.export_format,
            quality: self.export_quality,
            custom_bitrate_mbps: self.bitrate_mbps,
            width: self.output_width,
            height: self.output_height,
            fps: self.frame_rate,
            duration: self.duration,
            frame_files_option: self.frame_files_option,
            ffmpeg_path: self.ffmpeg_info.path.clone(),
        };

        let starless = self.starless_image.clone();
        let stars = self.extracted_stars.clone();
        let base_params = self.build_render_params(self.output_width, self.output_height);
        let tx = self.tx.clone();

        std::thread::spawn(move || {
            let result = video_exporter::export_video(
                &config,
                &cancel_flag,
                |progress, w, h| {
                    let mut p = base_params.clone();
                    p.output_width = w;
                    p.output_height = h;
                    star_engine::render_frame(progress, starless.as_deref(), &stars, &p)
                },
                |progress, current, total| {
                    let _ = tx.send(BackgroundEvent::ExportProgress {
                        progress,
                        current,
                        total,
                    });
                },
            );
            let _ = tx.send(BackgroundEvent::ExportFinished { result });
        });
    }

    pub fn cancel_export(&mut self) {
        self.export_cancel.store(true, Ordering::Relaxed);
        self.is_exporting = false;
        self.log("Video-Export abgebrochen.");
    }

    pub fn poll_background_events(&mut self) -> bool {
        let mut any_event = false;
        let mut trigger_reanalyze = false;

        while let Ok(evt) = self.rx.try_recv() {
            any_event = true;
            match evt {
                BackgroundEvent::LoadingMessage(msg) => {
                    self.loading_progress_message = msg;
                }
                BackgroundEvent::StarlessLoaded { path, result } => {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Starless")
                        .to_string();
                    match result {
                        Ok(img) => {
                            let w = img.width;
                            let h = img.height;
                            self.starless_image = Some(Arc::new(img));
                            if self.image_width == 0 {
                                self.image_width = w;
                                self.image_height = h;
                                self.update_resolution_from_preset();
                            }
                            self.framing_texture_dirty = true;
                            self.preview_texture_dirty = true;
                            self.log(format!(
                                "Starless-Bild geladen: {} ({}x{} px)",
                                name, w, h
                            ));
                        }
                        Err(err) => {
                            self.log(format!("Fehler beim Laden von Starless: {}", err));
                        }
                    }
                }
                BackgroundEvent::StarsLoaded { path, result } => {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Stars-Only")
                        .to_string();
                    match result {
                        Ok(img) => {
                            let w = img.width;
                            let h = img.height;
                            self.stars_image = Some(Arc::new(img));
                            if self.image_width == 0 {
                                self.image_width = w;
                                self.image_height = h;
                                self.update_resolution_from_preset();
                            }
                            self.framing_texture_dirty = true;
                            self.preview_texture_dirty = true;
                            trigger_reanalyze = true;
                            self.log(format!(
                                "Stars-Only-Bild geladen: {} ({}x{} px)",
                                name, w, h
                            ));
                        }
                        Err(err) => {
                            self.log(format!("Fehler beim Laden von Stars-Only: {}", err));
                        }
                    }
                }
                BackgroundEvent::LoadingDone => {
                    self.is_loading_images = false;
                    self.loading_progress_message.clear();
                }
                BackgroundEvent::StarsAnalyzed { generation, stars } => {
                    if generation == self.star_analysis_generation {
                        let count = stars.len();
                        self.extracted_stars = Arc::new(stars);
                        self.is_analyzing_stars = false;
                        self.preview_texture_dirty = true;
                        self.log(format!(
                            "Analyse abgeschlossen: {} Sterne erkannt und mit 3D-Tiefen versehen.",
                            count
                        ));
                    }
                }
                BackgroundEvent::ExportProgress {
                    progress,
                    current,
                    total,
                } => {
                    self.export_progress = progress;
                    self.current_export_frame = current;
                    self.total_export_frames = total;
                }
                BackgroundEvent::ExportFinished { result } => {
                    self.is_exporting = false;
                    match result {
                        Ok(path) => {
                            let name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("Ausgabe")
                                .to_string();
                            self.log(format!(
                                "Video-Export erfolgreich abgeschlossen! Gespeichert unter: {}",
                                name
                            ));
                            video_exporter::reveal_in_file_manager(&path);
                        }
                        Err(err) => {
                            if !err.contains("abgebrochen") {
                                self.log(format!("Export-Fehler: {}", err));
                            }
                        }
                    }
                }
            }
        }

        if trigger_reanalyze {
            self.reanalyze_stars();
        }

        any_event
    }

    pub fn update_playback(&mut self) -> bool {
        if !self.is_playing {
            self.last_playback_tick = None;
            return false;
        }
        let now = Instant::now();
        let dt = if let Some(last) = self.last_playback_tick {
            now.duration_since(last).as_secs_f64()
        } else {
            0.0
        };
        self.last_playback_tick = Some(now);

        if dt > 0.0 && self.duration > 0.0 {
            let mut next = self.current_time + dt / self.duration;
            if next > 1.0 {
                next %= 1.0;
            }
            self.current_time = next;
            self.preview_texture_dirty = true;
        }
        true
    }

    pub fn handle_dropped_paths(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if name.contains("starless") {
                self.load_images(Some(path), None);
            } else if name.contains("star") {
                self.load_images(None, Some(path));
            } else if self.starless_path.is_none() {
                self.load_images(Some(path), None);
            } else {
                self.load_images(None, Some(path));
            }
        }
    }

    pub fn apply_speed_profile(&mut self) {
        match self.speed_profile {
            SpeedProfile::FastArrival => self.speed_curve = -100.0,
            SpeedProfile::ConstantRate => self.speed_curve = 0.0,
            SpeedProfile::AcceleratingFlight => self.speed_curve = 80.0,
        }
        self.mark_preview_dirty();
    }

    // MARK: - Tab Resets
    pub fn reset_input_defaults(&mut self) {
        self.nebula_brightness = 1.00;
        self.stars_brightness = 1.00;
        self.mark_preview_dirty();
        self.log("Input-Einstellungen auf Standardwerte zurückgesetzt.");
    }

    pub fn reset_framing_defaults(&mut self) {
        self.start_view_mode = StartViewMode::FullImage;
        self.start_center = [0.5, 0.5];
        self.start_width = 0.60;
        self.edge_softness = 2.0;
        self.outside_image_mode = OutsideImageMode::BackgroundColor;

        self.end_view_mode = EndViewMode::FocalPointZoom;
        self.focal_point = [0.5, 0.5];
        self.zoom = 2.50;
        self.crop_center = [0.5, 0.5];
        self.crop_width = 0.40;
        self.auto_constrain_framing = true;
        self.mark_preview_dirty();
        self.log("Framing-Einstellungen auf Standardwerte zurückgesetzt.");
    }

    pub fn reset_motion_defaults(&mut self) {
        self.resolution_preset = ResolutionPreset::Match1920;
        self.update_resolution_from_preset();
        self.frame_rate = 30;
        self.duration = 12.0;
        self.easing = MotionEasing::Cinematic;
        self.speed_profile = SpeedProfile::FastArrival;
        self.speed_curve = -100.0;
        self.camera_roll = 0.0;
        self.drift = 0.0;
        self.drift_direction = 0.0;
        self.mark_preview_dirty();
        self.log("Motion-Einstellungen auf Standardwerte zurückgesetzt.");
    }

    pub fn reset_stars_depth_defaults(&mut self) {
        self.star_sensitivity = 0.50;
        self.max_stars = 50_000;
        self.star_growth = 0.30;
        self.near_brightening = 0.60;
        self.star_depth_order = StarDepthOrder::Random;
        self.show_advanced_depth = true;

        self.nearest_star_distance = 0.20;
        self.stars_spread_in_depth = 0.55;
        self.bg_star_motion = 150.0;
        self.brightness_bias = 0.70;
        self.max_growth = 7.0;
        self.mark_preview_dirty();

        if self.stars_image.is_some() {
            self.reanalyze_stars();
        }
        self.log("Stars & Depth-Einstellungen auf Standardwerte zurückgesetzt.");
    }

    pub fn reset_effects_defaults(&mut self) {
        self.glow_enabled = false;
        self.glow_strength = 0.35;
        self.glow_size = 1.00;

        self.twinkle_enabled = false;
        self.twinkle_amount = 0.08;
        self.twinkle_speed = 1.00;

        self.motion_blur_enabled = false;
        self.shutter_angle = 180.0;
        self.blur_nebula = true;

        self.motion_trails_enabled = false;
        self.trail_length = 0.20;
        self.trail_fade_out = 0.50;
        self.trail_intensity = 0.20;

        self.vignette_enabled = false;
        self.vignette_amount = 0.20;
        self.vignette_softness = 0.30;
        self.mark_preview_dirty();
        self.log("Effekte auf Standardwerte zurückgesetzt.");
    }

    pub fn reset_export_defaults(&mut self) {
        self.file_name = "AstroFly_Flight".to_string();
        self.overwrite_existing = true;
        self.export_video_file = true;
        self.export_format = VideoExportFormat::Mp4H264;
        self.export_quality = ExportQuality::High;
        self.target_size_mb = 150.0;
        self.bitrate_mbps = 40.0;
        self.frame_files_option = FrameFilesOption::None;
        self.log("Export-Einstellungen auf Standardwerte zurückgesetzt.");
    }
}
