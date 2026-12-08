use crate::image_loader::{save_rgba_as_png, save_rgba_as_tiff16};
use crate::models::{ExportQuality, FrameFilesOption, VideoExportFormat};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct FfmpegInfo {
    pub path: Option<PathBuf>,
    pub version_line: String,
    pub renderer_summary: String,
    pub details_line: String,
}

/// Locates FFmpeg in PATH, standard Homebrew locations, or alongside the app binary.
pub fn detect_ffmpeg() -> FfmpegInfo {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(windows)]
            candidates.push(dir.join("ffmpeg.exe"));
            #[cfg(not(windows))]
            candidates.push(dir.join("ffmpeg"));
        }
    }

    candidates.push(PathBuf::from("ffmpeg"));

    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/opt/homebrew/bin/ffmpeg"));
        candidates.push(PathBuf::from("/usr/local/bin/ffmpeg"));
    }

    #[cfg(target_os = "linux")]
    {
        candidates.push(PathBuf::from("/usr/bin/ffmpeg"));
        candidates.push(PathBuf::from("/usr/local/bin/ffmpeg"));
    }

    for candidate in candidates {
        if let Ok(out) = Command::new(&candidate).arg("-version").output() {
            if out.status.success() {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let version_line = stdout.lines().next().unwrap_or("ffmpeg").to_string();
                let short_ver = version_line
                    .split_whitespace()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" ");
                return FfmpegInfo {
                    path: Some(candidate),
                    version_line,
                    renderer_summary: format!("Automatic (Multi-Core Rust + {})", short_ver),
                    details_line: "Encoders: H.264 (x264) / HEVC (x265) / Apple ProRes 422".to_string(),
                };
            }
        }
    }

    FfmpegInfo {
        path: None,
        version_line: "Nicht gefunden".to_string(),
        renderer_summary: "FFmpeg nicht gefunden (Einzelbild-Export verfügbar)".to_string(),
        details_line: "Für MP4/MOV-Export bitte FFmpeg installieren (Homebrew/Winget installiert es automatisch).".to_string(),
    }
}

pub struct ExportJobConfig {
    pub output_folder: PathBuf,
    pub file_name: String,
    pub overwrite_existing: bool,
    pub export_video_file: bool,
    pub format: VideoExportFormat,
    pub quality: ExportQuality,
    pub custom_bitrate_mbps: f64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration: f64,
    pub frame_files_option: FrameFilesOption,
    pub ffmpeg_path: Option<PathBuf>,
}

pub fn export_video<F, P>(
    config: &ExportJobConfig,
    cancel_flag: &Arc<AtomicBool>,
    render_frame_fn: F,
    mut on_progress: P,
) -> Result<PathBuf, String>
where
    F: Fn(f64, u32, u32) -> Option<Vec<u8>>,
    P: FnMut(f64, usize, usize),
{
    let render_width = if config.width % 2 == 0 {
        config.width
    } else {
        config.width + 1
    };
    let render_height = if config.height % 2 == 0 {
        config.height
    } else {
        config.height + 1
    };

    let total_frames = (config.duration * config.fps as f64) as usize;
    if total_frames == 0 {
        return Err("Ungültige Videodauer oder Bildrate (0 Frames).".to_string());
    }

    if !config.export_video_file && config.frame_files_option == FrameFilesOption::None {
        return Err("Bitte entweder 'Video file' aktivieren oder ein Einzelbildformat wählen.".to_string());
    }

    let safe_name = if config.file_name.trim().is_empty() {
        "AstroFly_Flight"
    } else {
        config.file_name.trim()
    };

    let video_path = config
        .output_folder
        .join(format!("{}.{}", safe_name, config.format.extension()));

    if config.export_video_file {
        if video_path.exists() && !config.overwrite_existing {
            return Err(format!(
                "Zieldatei '{}' existiert bereits und Überschreiben ist deaktiviert.",
                video_path.display()
            ));
        }
        if video_path.exists() {
            let _ = std::fs::remove_file(&video_path);
        }
    }

    let frame_folder = if config.frame_files_option != FrameFilesOption::None {
        let folder = config.output_folder.join(format!("{}_frames", safe_name));
        std::fs::create_dir_all(&folder)
            .map_err(|e| format!("Konnte Frame-Ordner nicht erstellen: {}", e))?;
        Some(folder)
    } else {
        None
    };

    let mut ffmpeg_child = if config.export_video_file {
        let ffmpeg_bin = config.ffmpeg_path.as_ref().ok_or_else(|| {
            "FFmpeg wurde nicht gefunden. Bitte FFmpeg installieren, um MP4/MOV-Videos zu exportieren."
                .to_string()
        })?;

        let mut cmd = Command::new(ffmpeg_bin);
        cmd.arg("-y")
            .arg("-f")
            .arg("rawvideo")
            .arg("-vcodec")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("rgba")
            .arg("-s")
            .arg(format!("{}x{}", render_width, render_height))
            .arg("-r")
            .arg(config.fps.to_string())
            .arg("-i")
            .arg("pipe:0");

        let bitrate_bps = match config.quality {
            ExportQuality::High => {
                (render_width as f64 * render_height as f64 * config.fps as f64 * 0.15) as u64
            }
            ExportQuality::Maximum => {
                (render_width as f64 * render_height as f64 * config.fps as f64 * 0.30) as u64
            }
            ExportQuality::Custom => (config.custom_bitrate_mbps.max(1.0) * 1_000_000.0) as u64,
        };
        let bitrate_k = (bitrate_bps / 1000).max(500);

        match config.format {
            VideoExportFormat::Mp4H264 => {
                cmd.args([
                    "-c:v",
                    "libx264",
                    "-preset",
                    "medium",
                    "-pix_fmt",
                    "yuv420p",
                    "-b:v",
                    &format!("{}k", bitrate_k),
                    "-movflags",
                    "+faststart",
                ]);
            }
            VideoExportFormat::Mp4Hevc => {
                cmd.args([
                    "-c:v",
                    "libx265",
                    "-preset",
                    "medium",
                    "-pix_fmt",
                    "yuv420p",
                    "-tag:v",
                    "hvc1",
                    "-b:v",
                    &format!("{}k", bitrate_k),
                    "-movflags",
                    "+faststart",
                ]);
            }
            VideoExportFormat::ProRes => {
                cmd.args([
                    "-c:v",
                    "prores_ks",
                    "-profile:v",
                    "2",
                    "-vendor",
                    "apl0",
                    "-pix_fmt",
                    "yuv422p10le",
                ]);
            }
        }

        cmd.arg(&video_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("FFmpeg konnte nicht gestartet werden: {}", e))?;
        Some(child)
    } else {
        None
    };

    let mut ffmpeg_stdin = ffmpeg_child.as_mut().and_then(|c| c.stdin.take());

    for frame_index in 0..total_frames {
        if cancel_flag.load(Ordering::Relaxed) {
            drop(ffmpeg_stdin);
            if let Some(mut child) = ffmpeg_child {
                let _ = child.kill();
                let _ = child.wait();
            }
            if config.export_video_file && video_path.exists() {
                let _ = std::fs::remove_file(&video_path);
            }
            return Err("Export vom Benutzer abgebrochen.".to_string());
        }

        let progress_time = if total_frames > 1 {
            frame_index as f64 / (total_frames - 1) as f64
        } else {
            0.0
        };

        let Some(rgba) = render_frame_fn(progress_time, render_width, render_height) else {
            continue;
        };

        if let Some(ref folder) = frame_folder {
            let num = format!("{:05}", frame_index);
            match config.frame_files_option {
                FrameFilesOption::Png => {
                    let frame_path = folder.join(format!("frame_{}.png", num));
                    save_rgba_as_png(render_width, render_height, &rgba, &frame_path)?;
                }
                FrameFilesOption::Tiff => {
                    let frame_path = folder.join(format!("frame_{}.tiff", num));
                    save_rgba_as_tiff16(render_width, render_height, &rgba, &frame_path)?;
                }
                FrameFilesOption::None => {}
            }
        }

        if let Some(ref mut stdin) = ffmpeg_stdin {
            stdin
                .write_all(&rgba)
                .map_err(|e| format!("Fehler beim Übertragen von Frame {} an FFmpeg: {}", frame_index, e))?;
        }

        let progress = (frame_index + 1) as f64 / total_frames as f64;
        on_progress(progress, frame_index + 1, total_frames);
    }

    // Close stdin so FFmpeg finalizes the container
    drop(ffmpeg_stdin);

    if let Some(child) = ffmpeg_child {
        let output = child
            .wait_with_output()
            .map_err(|e| format!("Fehler beim Beenden von FFmpeg: {}", e))?;
        if !output.status.success() {
            let err_msg = String::from_utf8_lossy(&output.stderr);
            let tail: Vec<&str> = err_msg.lines().rev().take(6).collect();
            let summary: Vec<&str> = tail.into_iter().rev().collect();
            return Err(format!("FFmpeg-Export fehlgeschlagen:\n{}", summary.join("\n")));
        }
    }

    if config.export_video_file {
        Ok(video_path)
    } else {
        Ok(frame_folder.unwrap_or_else(|| config.output_folder.clone()))
    }
}

/// Reveals a file or folder in the native OS file manager (Finder / Explorer / Linux file manager).
pub fn reveal_in_file_manager(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg("-R").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        EndViewMode, MotionEasing, OutsideImageMode, RgbaImage, StarDepthOrder, StartViewMode,
    };
    use crate::star_engine::{self, RenderParams};

    #[test]
    fn end_to_end_export_mp4_and_frames() {
        let info = detect_ffmpeg();
        let Some(ffmpeg_path) = info.path else {
            // Skip FFmpeg test on environments without ffmpeg installed
            return;
        };

        let tmp_dir = std::env::temp_dir().join("astro_fly_e2e_test");
        let _ = std::fs::remove_dir_all(&tmp_dir);
        std::fs::create_dir_all(&tmp_dir).unwrap();

        let nebula = RgbaImage::new(64, 64, vec![20, 40, 80, 255].repeat(64 * 64));
        let mut star_px = vec![0u8; 64 * 64 * 4];
        for i in 0..(64 * 64) {
            star_px[i * 4 + 3] = 255;
        }
        // Bright star at center
        for y in 28..=36 {
            for x in 28..=36 {
                let d2 = ((x as i32 - 32).pow(2) + (y as i32 - 32).pow(2)) as f64;
                let v = (255.0 * (-d2 / 3.0).exp()).round() as u8;
                let idx = (y * 64 + x) * 4;
                star_px[idx] = v;
                star_px[idx + 1] = v;
                star_px[idx + 2] = v;
            }
        }
        let stars_img = RgbaImage::new(64, 64, star_px);
        let stars = star_engine::extract_stars(&stars_img, 0.5, 100, StarDepthOrder::Random, 0.55, 0.7);
        assert!(!stars.is_empty());

        let params = RenderParams {
            output_width: 128,
            output_height: 96,
            fps: 10,
            duration: 0.5,
            nebula_brightness: 1.0,
            stars_brightness: 1.0,
            start_view_mode: StartViewMode::FullImage,
            start_center: [0.5, 0.5],
            start_width: 0.6,
            edge_softness: 2.0,
            outside_image_mode: OutsideImageMode::Black,
            end_view_mode: EndViewMode::FocalPointZoom,
            focal_point: [0.5, 0.5],
            target_zoom: 2.0,
            crop_center: [0.5, 0.5],
            crop_width: 0.4,
            auto_constrain_framing: true,
            easing: MotionEasing::Cinematic,
            speed_curve: -100.0,
            camera_roll_deg: 5.0,
            drift_percent: 0.0,
            drift_direction_deg: 0.0,
            star_growth: 0.3,
            near_brightening: 0.6,
            nearest_star_dist: 0.2,
            stars_spread_in_depth: 0.55,
            bg_star_motion_percent: 150.0,
            max_growth: 7.0,
            glow_enabled: true,
            glow_strength: 0.35,
            glow_size: 1.0,
            twinkle_enabled: true,
            twinkle_amount: 0.08,
            twinkle_speed: 1.0,
            motion_blur_enabled: false,
            shutter_angle: 180.0,
            blur_nebula: true,
            motion_trails_enabled: true,
            motion_trail_length: 0.2,
            motion_trail_fade: 0.5,
            motion_trail_intensity: 0.2,
            vignette_enabled: true,
            vignette_amount: 0.2,
            vignette_softness: 0.3,
        };

        let cfg = ExportJobConfig {
            output_folder: tmp_dir.clone(),
            file_name: "test_flight".to_string(),
            overwrite_existing: true,
            export_video_file: true,
            format: VideoExportFormat::Mp4H264,
            quality: ExportQuality::High,
            custom_bitrate_mbps: 10.0,
            width: 128,
            height: 96,
            fps: 10,
            duration: 0.5,
            frame_files_option: FrameFilesOption::Tiff,
            ffmpeg_path: Some(ffmpeg_path),
        };

        let cancel = Arc::new(AtomicBool::new(false));
        let mut last_frame = 0usize;
        let out_path = export_video(
            &cfg,
            &cancel,
            |progress, w, h| {
                let mut p = params.clone();
                p.output_width = w;
                p.output_height = h;
                star_engine::render_frame(progress, Some(&nebula), &stars, &p)
            },
            |_prog, cur, _tot| {
                last_frame = cur;
            },
        )
        .expect("MP4 export should succeed");

        assert_eq!(last_frame, 5);
        assert!(out_path.exists());
        assert!(std::fs::metadata(&out_path).unwrap().len() > 500);
        assert!(tmp_dir
            .join("test_flight_frames")
            .join("frame_00000.tiff")
            .exists());

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
