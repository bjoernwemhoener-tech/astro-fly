use chrono::{DateTime, Local};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Input,
    Framing,
    Motion,
    StarsDepth,
    Effects,
    Export,
    Log,
}

impl ActiveTab {
    pub const ALL: [ActiveTab; 7] = [
        ActiveTab::Input,
        ActiveTab::Framing,
        ActiveTab::Motion,
        ActiveTab::StarsDepth,
        ActiveTab::Effects,
        ActiveTab::Export,
        ActiveTab::Log,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ActiveTab::Input => "Input",
            ActiveTab::Framing => "Framing",
            ActiveTab::Motion => "Motion",
            ActiveTab::StarsDepth => "Stars & depth",
            ActiveTab::Effects => "Effects",
            ActiveTab::Export => "Export",
            ActiveTab::Log => "Log",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartViewMode {
    FullImage,
    Custom,
}

impl StartViewMode {
    pub const ALL: [StartViewMode; 2] = [StartViewMode::FullImage, StartViewMode::Custom];

    pub fn label(&self) -> &'static str {
        match self {
            StartViewMode::FullImage => "Full image (whole image visible)",
            StartViewMode::Custom => "Custom framing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutsideImageMode {
    BackgroundColor,
    Black,
}

impl OutsideImageMode {
    pub const ALL: [OutsideImageMode; 2] = [
        OutsideImageMode::BackgroundColor,
        OutsideImageMode::Black,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            OutsideImageMode::BackgroundColor => "Image background colour",
            OutsideImageMode::Black => "Black",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndViewMode {
    FocalPointZoom,
    ZoomToCrop,
}

impl EndViewMode {
    pub fn label(&self) -> &'static str {
        match self {
            EndViewMode::FocalPointZoom => "Focal point + zoom",
            EndViewMode::ZoomToCrop => "Zoom to target crop",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionPreset {
    Match1920,
    Match2560,
    Match3840,
    Hd1080,
    Uhd4K,
}

impl ResolutionPreset {
    pub const ALL: [ResolutionPreset; 5] = [
        ResolutionPreset::Match1920,
        ResolutionPreset::Match2560,
        ResolutionPreset::Match3840,
        ResolutionPreset::Hd1080,
        ResolutionPreset::Uhd4K,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ResolutionPreset::Match1920 => "Match image shape - long edge 1920 px",
            ResolutionPreset::Match2560 => "Match image shape - long edge 2560 px",
            ResolutionPreset::Match3840 => "Match image shape - long edge 3840 px",
            ResolutionPreset::Hd1080 => "1080p (1920 x 1080)",
            ResolutionPreset::Uhd4K => "4K UHD (3840 x 2160)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionEasing {
    Cinematic,
    Linear,
    Smooth,
    Decelerating,
}

impl MotionEasing {
    pub const ALL: [MotionEasing; 4] = [
        MotionEasing::Cinematic,
        MotionEasing::Linear,
        MotionEasing::Smooth,
        MotionEasing::Decelerating,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            MotionEasing::Cinematic => "Cinematic (quick start, long glide)",
            MotionEasing::Linear => "Linear (constant zoom)",
            MotionEasing::Smooth => "Smooth (ease-in-out)",
            MotionEasing::Decelerating => "Decelerating zoom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedProfile {
    FastArrival,
    ConstantRate,
    AcceleratingFlight,
}

impl SpeedProfile {
    pub const ALL: [SpeedProfile; 3] = [
        SpeedProfile::FastArrival,
        SpeedProfile::ConstantRate,
        SpeedProfile::AcceleratingFlight,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SpeedProfile::FastArrival => "Fast arrival, settling (decelerating zoom)",
            SpeedProfile::ConstantRate => "Constant zoom rate",
            SpeedProfile::AcceleratingFlight => "Flight speed accelerating towards end",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarDepthOrder {
    Random,
    SmallStarsFirst,
    LargeStarsFirst,
    CustomGroups,
}

impl StarDepthOrder {
    pub const ALL: [StarDepthOrder; 4] = [
        StarDepthOrder::Random,
        StarDepthOrder::SmallStarsFirst,
        StarDepthOrder::LargeStarsFirst,
        StarDepthOrder::CustomGroups,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            StarDepthOrder::Random => "Random (classic look)",
            StarDepthOrder::SmallStarsFirst => "By star size: small stars first",
            StarDepthOrder::LargeStarsFirst => "By star size: large stars first",
            StarDepthOrder::CustomGroups => "Custom size groups",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoExportFormat {
    Mp4H264,
    Mp4Hevc,
    ProRes,
}

impl VideoExportFormat {
    pub const ALL: [VideoExportFormat; 3] = [
        VideoExportFormat::Mp4H264,
        VideoExportFormat::Mp4Hevc,
        VideoExportFormat::ProRes,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            VideoExportFormat::Mp4H264 => "MP4 - H.264 (most compatible)",
            VideoExportFormat::Mp4Hevc => "MP4 - HEVC (H.265 high efficiency)",
            VideoExportFormat::ProRes => "MOV - Apple ProRes 422 (high quality master)",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            VideoExportFormat::Mp4H264 | VideoExportFormat::Mp4Hevc => "mp4",
            VideoExportFormat::ProRes => "mov",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportQuality {
    High,
    Maximum,
    Custom,
}

impl ExportQuality {
    pub const ALL: [ExportQuality; 3] = [
        ExportQuality::High,
        ExportQuality::Maximum,
        ExportQuality::Custom,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ExportQuality::High => "High (recommended)",
            ExportQuality::Maximum => "Maximum",
            ExportQuality::Custom => "Custom bitrate",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameFilesOption {
    None,
    Png,
    Tiff,
}

impl FrameFilesOption {
    pub const ALL: [FrameFilesOption; 3] = [
        FrameFilesOption::None,
        FrameFilesOption::Png,
        FrameFilesOption::Tiff,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            FrameFilesOption::None => "Do not save frames",
            FrameFilesOption::Png => "PNG (8-bit)",
            FrameFilesOption::Tiff => "TIFF (16-bit)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewMode {
    Framing,
    RenderPreview,
}

impl PreviewMode {
    pub const ALL: [PreviewMode; 2] = [PreviewMode::Framing, PreviewMode::RenderPreview];

    pub fn label(&self) -> &'static str {
        match self {
            PreviewMode::Framing => "Framing",
            PreviewMode::RenderPreview => "Render preview",
        }
    }
}

/// 8-bit RGBA image buffer (top-left origin, row-major, 4 bytes per pixel).
#[derive(Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA8 pixel data (length == width * height * 4).
    pub pixels: Vec<u8>,
    /// Average border color (r, g, b) in 0..=1, used for `OutsideImageMode::BackgroundColor`.
    pub edge_color: [f32; 3],
}

impl RgbaImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        let edge_color = compute_edge_color(width, height, &pixels);
        Self {
            width,
            height,
            pixels,
            edge_color,
        }
    }
}

fn compute_edge_color(width: u32, height: u32, pixels: &[u8]) -> [f32; 3] {
    if width == 0 || height == 0 || pixels.len() < (width as usize * height as usize * 4) {
        return [0.0, 0.0, 0.0];
    }
    let w = width as usize;
    let h = height as usize;
    let mut r_sum = 0.0_f64;
    let mut g_sum = 0.0_f64;
    let mut b_sum = 0.0_f64;
    let mut count = 0_usize;

    let step_x = (w / 64).max(1);
    let step_y = (h / 64).max(1);

    for x in (0..w).step_by(step_x) {
        for &y in &[0, h - 1] {
            let idx = (y * w + x) * 4;
            r_sum += pixels[idx] as f64;
            g_sum += pixels[idx + 1] as f64;
            b_sum += pixels[idx + 2] as f64;
            count += 1;
        }
    }
    for y in (0..h).step_by(step_y) {
        for &x in &[0, w - 1] {
            let idx = (y * w + x) * 4;
            r_sum += pixels[idx] as f64;
            g_sum += pixels[idx + 1] as f64;
            b_sum += pixels[idx + 2] as f64;
            count += 1;
        }
    }

    if count == 0 {
        return [0.0, 0.0, 0.0];
    }
    let denom = count as f64 * 255.0;
    [
        (r_sum / denom) as f32,
        (g_sum / denom) as f32,
        (b_sum / denom) as f32,
    ]
}

/// Premultiplied RGBA cutout sprite of an individual photographed star.
#[derive(Clone)]
pub struct StarSprite {
    pub width: u32,
    pub height: u32,
    /// Premultiplied RGBA8 data (length == width * height * 4).
    pub pixels: Vec<u8>,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct ExtractedStar {
    pub id: usize,
    /// Normalized coordinates in image [0, 1] (0 = top, 1 = bottom)
    pub x: f64,
    pub y: f64,
    pub source_pixel_x: usize,
    pub source_pixel_y: usize,
    pub radius: f64,
    pub brightness: f64,
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    /// Assigned 3D depth [0.0 = closest, 1.0 = farthest background]
    pub depth: f64,
    /// Normalized flight progress time (0.0 to 1.0) when this star passes the camera.
    /// If < 0.0, this star is a distant background star that never passes the camera.
    pub pass_progress: f64,
    pub phase: f64,
    /// Actual photographic star cutout sprite
    pub sprite: Option<Arc<StarSprite>>,
    pub sprite_width: f64,
    pub sprite_height: f64,
    pub source_image_width: f64,
    pub source_image_height: f64,
}

#[derive(Clone)]
pub struct LogEntry {
    pub timestamp: DateTime<Local>,
    pub message: String,
}

impl LogEntry {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            timestamp: Local::now(),
            message: message.into(),
        }
    }

    pub fn formatted_time(&self) -> String {
        self.timestamp.format("%H:%M:%S").to_string()
    }
}
