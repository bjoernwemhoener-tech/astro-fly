use crate::models::{
    EndViewMode, ExtractedStar, MotionEasing, OutsideImageMode, RgbaImage, StarDepthOrder,
    StarSprite, StartViewMode,
};
use rand::seq::SliceRandom;
use rand::Rng;
use rayon::prelude::*;
use std::f64::consts::PI;
use std::sync::Arc;

#[derive(Clone)]
#[allow(dead_code)]
pub struct RenderParams {
    pub output_width: u32,
    pub output_height: u32,
    pub fps: u32,
    pub duration: f64,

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
    pub target_zoom: f64,
    pub crop_center: [f64; 2],
    pub crop_width: f64,
    pub auto_constrain_framing: bool,

    // Motion
    pub easing: MotionEasing,
    pub speed_curve: f64,
    pub camera_roll_deg: f64,
    pub drift_percent: f64,
    pub drift_direction_deg: f64,

    // Stars & Depth
    pub star_growth: f64,
    pub near_brightening: f64,
    pub nearest_star_dist: f64,
    pub stars_spread_in_depth: f64,
    pub bg_star_motion_percent: f64,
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
    pub motion_trail_length: f64,
    pub motion_trail_fade: f64,
    pub motion_trail_intensity: f64,

    pub vignette_enabled: bool,
    pub vignette_amount: f64,
    pub vignette_softness: f64,
}

/// Extracts stars with photographic sprites and 3D depth assignments from a stars-only image.
pub fn extract_stars(
    stars_image: &RgbaImage,
    sensitivity: f64,
    max_stars: usize,
    depth_order: StarDepthOrder,
    stars_spread_in_depth: f64,
    brightness_bias: f64,
) -> Vec<ExtractedStar> {
    let width = stars_image.width as usize;
    let height = stars_image.height as usize;
    if width < 5 || height < 5 {
        return Vec::new();
    }
    let pixel_data = &stars_image.pixels;

    let get_luminance = |x: usize, y: usize| -> u32 {
        let offset = (y * width + x) * 4;
        let r = pixel_data[offset] as u32;
        let g = pixel_data[offset + 1] as u32;
        let b = pixel_data[offset + 2] as u32;
        (r * 299 + g * 587 + b * 114) / 1000
    };

    // 1. Sample background noise floor
    let mut rng = rand::thread_rng();
    let sample_count = 1000usize;
    let mut sample_sum = 0u64;
    for _ in 0..sample_count {
        let rx = rng.gen_range(0..width);
        let ry = rng.gen_range(0..height);
        sample_sum += get_luminance(rx, ry) as u64;
    }
    let bg_lum = (sample_sum / sample_count as u64) as u32;

    // Threshold based on sensitivity
    let min_contrast = ((35.0 - sensitivity * 29.0) as i32).max(6) as u32;
    let threshold = (bg_lum + min_contrast).max(10);

    // Non-Maximum Suppression (NMS) grid
    let mut suppressed = vec![false; width * height];

    struct StarCandidate {
        x: usize,
        y: usize,
        lum: u32,
        radius: usize,
        r: f64,
        g: f64,
        b: f64,
    }

    let mut candidates = Vec::with_capacity((max_stars * 2).min(40_000));

    for y in 2..(height - 2) {
        let row_offset = y * width;
        for x in 2..(width - 2) {
            let pixel_index = row_offset + x;
            if suppressed[pixel_index] {
                continue;
            }

            let lum = get_luminance(x, y);
            if lum < threshold {
                continue;
            }

            // 8-neighbor local peak with strict tie-breaking
            let n_lum = get_luminance(x, y - 1);
            let s_lum = get_luminance(x, y + 1);
            let w_lum = get_luminance(x - 1, y);
            let e_lum = get_luminance(x + 1, y);
            let nw_lum = get_luminance(x - 1, y - 1);
            let ne_lum = get_luminance(x + 1, y - 1);
            let sw_lum = get_luminance(x - 1, y + 1);
            let se_lum = get_luminance(x + 1, y + 1);

            if lum > n_lum
                && lum >= s_lum
                && lum > w_lum
                && lum >= e_lum
                && lum > nw_lum
                && lum >= se_lum
                && lum > ne_lum
                && lum >= sw_lum
            {
                let avg_neighbor = (n_lum + s_lum + w_lum + e_lum) / 4;
                if lum <= avg_neighbor + 2 {
                    continue;
                }

                // Measure star core radius
                let mut radius = 1usize;
                let mut prev_cross_lum = lum;
                let bg_cutoff = (threshold / 2).max(bg_lum + 3);

                while radius < 24 {
                    let east = if x + radius < width {
                        get_luminance(x + radius, y)
                    } else {
                        0
                    };
                    let west = if x >= radius {
                        get_luminance(x - radius, y)
                    } else {
                        0
                    };
                    let south = if y + radius < height {
                        get_luminance(x, y + radius)
                    } else {
                        0
                    };
                    let north = if y >= radius {
                        get_luminance(x, y - radius)
                    } else {
                        0
                    };
                    let cross_lum = (east + west + south + north) / 4;

                    let drop = prev_cross_lum as i32 - cross_lum as i32;
                    if radius > 1 && (drop <= 1 || cross_lum <= bg_cutoff) {
                        break;
                    }
                    prev_cross_lum = cross_lum;
                    radius += 1;
                }

                // Suppress surrounding pixels in NMS grid
                let supp_r = radius.clamp(2, 16);
                let min_sy = y.saturating_sub(supp_r);
                let max_sy = (y + supp_r).min(height - 1);
                let min_sx = x.saturating_sub(supp_r);
                let max_sx = (x + supp_r).min(width - 1);

                for sy in min_sy..=max_sy {
                    let s_row = sy * width;
                    for sx in min_sx..=max_sx {
                        suppressed[s_row + sx] = true;
                    }
                }

                let offset = pixel_index * 4;
                candidates.push(StarCandidate {
                    x,
                    y,
                    lum,
                    radius,
                    r: pixel_data[offset] as f64 / 255.0,
                    g: pixel_data[offset + 1] as f64 / 255.0,
                    b: pixel_data[offset + 2] as f64 / 255.0,
                });
            }
        }
    }

    if candidates.len() > max_stars {
        candidates.sort_by(|a, b| {
            let p0 = a.lum as f64 * 0.7 + a.radius as f64 * 15.0;
            let p1 = b.lum as f64 * 0.7 + b.radius as f64 * 15.0;
            p1.total_cmp(&p0)
        });
        candidates.truncate(max_stars);
    }

    if candidates.is_empty() {
        return Vec::new();
    }

    // 2. Crop photographic star sprites in parallel
    let mut detected_stars: Vec<ExtractedStar> = candidates
        .par_iter()
        .enumerate()
        .map(|(id, cand)| {
            let max_safe_margin = cand
                .x
                .min(width - 1 - cand.x)
                .min(cand.y)
                .min(height - 1 - cand.y);
            let desired_margin = (cand.radius + 1).clamp(2, 16);
            let crop_margin = desired_margin.min(max_safe_margin).max(1);

            let crop_size = crop_margin * 2 + 1;
            let crop_x = cand.x - crop_margin;
            let crop_y = cand.y - crop_margin;

            let c0 = (crop_y * width + crop_x) * 4;
            let c1 = (crop_y * width + (crop_x + crop_size - 1)) * 4;
            let c2 = ((crop_y + crop_size - 1) * width + crop_x) * 4;
            let c3 = ((crop_y + crop_size - 1) * width + (crop_x + crop_size - 1)) * 4;

            let bg_r = (pixel_data[c0] as f32
                + pixel_data[c1] as f32
                + pixel_data[c2] as f32
                + pixel_data[c3] as f32)
                / 4.0;
            let bg_g = (pixel_data[c0 + 1] as f32
                + pixel_data[c1 + 1] as f32
                + pixel_data[c2 + 1] as f32
                + pixel_data[c3 + 1] as f32)
                / 4.0;
            let bg_b = (pixel_data[c0 + 2] as f32
                + pixel_data[c1 + 2] as f32
                + pixel_data[c2 + 2] as f32
                + pixel_data[c3 + 2] as f32)
                / 4.0;

            let mut sprite_buffer = vec![0u8; crop_size * crop_size * 4];
            let center_f = crop_margin as f32;
            let margin_f = crop_margin as f32;
            let margin_f2 = margin_f * margin_f;

            for sy in 0..crop_size {
                let py = crop_y + sy;
                let row_offset = py * width;
                let s_row_offset = sy * crop_size;
                let dy = sy as f32 - center_f;
                let dy2 = dy * dy;

                for sx in 0..crop_size {
                    let dx = sx as f32 - center_f;
                    let dist2 = dx * dx + dy2;
                    if dist2 >= margin_f2 {
                        continue;
                    }

                    let norm_r = dist2.sqrt() / margin_f;
                    let mask = if norm_r <= 0.4 {
                        1.0_f32
                    } else {
                        let t = (norm_r - 0.4) / 0.6;
                        0.5 * (1.0 + (std::f32::consts::PI * t).cos())
                    };

                    let px = crop_x + sx;
                    let p_offset = (row_offset + px) * 4;
                    let sub_r = (pixel_data[p_offset] as f32 - bg_r).max(0.0);
                    let sub_g = (pixel_data[p_offset + 1] as f32 - bg_g).max(0.0);
                    let sub_b = (pixel_data[p_offset + 2] as f32 - bg_b).max(0.0);

                    let star_intensity = sub_r.max(sub_g).max(sub_b) / 255.0;
                    let effective_alpha = (star_intensity * 1.8).min(1.0) * mask;

                    let final_a = (effective_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                    let a_norm = final_a as f32 / 255.0;

                    let s_offset = (s_row_offset + sx) * 4;
                    sprite_buffer[s_offset] =
                        (sub_r * mask * a_norm).round().clamp(0.0, 255.0) as u8;
                    sprite_buffer[s_offset + 1] =
                        (sub_g * mask * a_norm).round().clamp(0.0, 255.0) as u8;
                    sprite_buffer[s_offset + 2] =
                        (sub_b * mask * a_norm).round().clamp(0.0, 255.0) as u8;
                    sprite_buffer[s_offset + 3] = final_a;
                }
            }

            let mut local_rng = rand::thread_rng();
            let phase = local_rng.gen_range(0.0..(2.0 * PI));

            ExtractedStar {
                id,
                x: cand.x as f64 / width as f64,
                y: cand.y as f64 / height as f64,
                source_pixel_x: cand.x,
                source_pixel_y: cand.y,
                radius: cand.radius as f64,
                brightness: cand.lum as f64 / 255.0,
                red: cand.r,
                green: cand.g,
                blue: cand.b,
                depth: 0.5,
                pass_progress: -1.0,
                phase,
                sprite: Some(Arc::new(StarSprite {
                    width: crop_size as u32,
                    height: crop_size as u32,
                    pixels: sprite_buffer,
                })),
                sprite_width: crop_size as f64,
                sprite_height: crop_size as f64,
                source_image_width: width as f64,
                source_image_height: height as f64,
            }
        })
        .collect();

    // 3. Depth & Passing Assignment
    let total_count = detected_stars.len();
    match depth_order {
        StarDepthOrder::Random => {
            detected_stars.shuffle(&mut rng);
        }
        StarDepthOrder::SmallStarsFirst => {
            detected_stars.sort_by(|a, b| a.radius.total_cmp(&b.radius));
        }
        StarDepthOrder::LargeStarsFirst => {
            detected_stars.sort_by(|a, b| b.radius.total_cmp(&a.radius));
        }
        StarDepthOrder::CustomGroups => {
            detected_stars.sort_by(|a, b| {
                let s0 = a.radius * 0.7 + a.brightness * 0.3;
                let s1 = b.radius * 0.7 + b.brightness * 0.3;
                s0.total_cmp(&s1)
            });
        }
    }

    let flyby_share = stars_spread_in_depth.clamp(0.10, 0.95);
    let flyby_count = ((total_count as f64) * flyby_share) as usize;

    for (i, star) in detected_stars.iter_mut().enumerate() {
        if i < flyby_count {
            let fraction = i as f64 / flyby_count.max(1) as f64;
            let curved_fraction = fraction.powf((2.0 - brightness_bias).max(0.2));
            let pass_time = 0.08 + curved_fraction * 0.94;
            star.pass_progress = pass_time;
            star.depth = curved_fraction;
        } else {
            star.pass_progress = -1.0;
            star.depth = rng.gen_range(0.75..=1.0);
        }
    }

    detected_stars
}

/// Renders a single frame at normalized `progress_time` in [0.0, 1.0].
/// Returns an RGBA8 buffer of size `output_width * output_height * 4`.
pub fn render_frame(
    progress_time: f64,
    starless_image: Option<&RgbaImage>,
    stars: &[ExtractedStar],
    params: &RenderParams,
) -> Option<Vec<u8>> {
    let width = params.output_width as usize;
    let height = params.output_height as usize;
    if width == 0 || height == 0 {
        return None;
    }

    if params.motion_blur_enabled && params.shutter_angle > 1.0 {
        let total_frames = (params.duration * params.fps as f64).max(1.0);
        let shutter_span = (params.shutter_angle / 360.0) / total_frames;
        let samples = 5usize;
        let mut accum = vec![0.0_f32; width * height * 3];

        // If nebula shouldn't be blurred, render it once at the center progress time
        let fixed_nebula = if !params.blur_nebula {
            Some(render_single_pass(
                progress_time,
                starless_image,
                &[],
                params,
                false,
            ))
        } else {
            None
        };

        for s in 0..samples {
            let offset = ((s as f64 / (samples - 1) as f64) - 0.5) * shutter_span;
            let sample_t = (progress_time + offset).clamp(0.0, 1.0);
            let sub_frame = if params.blur_nebula {
                render_single_pass(sample_t, starless_image, stars, params, false)
            } else {
                render_single_pass(sample_t, None, stars, params, false)
            };

            accum
                .par_chunks_exact_mut(width * 3)
                .enumerate()
                .for_each(|(y, row)| {
                    let src_row = &sub_frame[y * width * 4..(y + 1) * width * 4];
                    for x in 0..width {
                        row[x * 3] += src_row[x * 4] as f32;
                        row[x * 3 + 1] += src_row[x * 4 + 1] as f32;
                        row[x * 3 + 2] += src_row[x * 4 + 2] as f32;
                    }
                });
        }

        let inv_samples = 1.0 / samples as f32;
        let mut out = vec![255u8; width * height * 4];
        out.par_chunks_exact_mut(width * 4)
            .enumerate()
            .for_each(|(y, out_row)| {
                let acc_row = &accum[y * width * 3..(y + 1) * width * 3];
                if let Some(ref neb) = fixed_nebula {
                    let neb_row = &neb[y * width * 4..(y + 1) * width * 4];
                    for x in 0..width {
                        let nr = neb_row[x * 4] as f32 / 255.0;
                        let ng = neb_row[x * 4 + 1] as f32 / 255.0;
                        let nb = neb_row[x * 4 + 2] as f32 / 255.0;
                        let sr = (acc_row[x * 3] * inv_samples) / 255.0;
                        let sg = (acc_row[x * 3 + 1] * inv_samples) / 255.0;
                        let sb = (acc_row[x * 3 + 2] * inv_samples) / 255.0;
                        // Screen blend stars onto fixed nebula
                        out_row[x * 4] =
                            ((1.0 - (1.0 - nr) * (1.0 - sr)) * 255.0).clamp(0.0, 255.0) as u8;
                        out_row[x * 4 + 1] =
                            ((1.0 - (1.0 - ng) * (1.0 - sg)) * 255.0).clamp(0.0, 255.0) as u8;
                        out_row[x * 4 + 2] =
                            ((1.0 - (1.0 - nb) * (1.0 - sb)) * 255.0).clamp(0.0, 255.0) as u8;
                        out_row[x * 4 + 3] = 255;
                    }
                } else {
                    for x in 0..width {
                        out_row[x * 4] = (acc_row[x * 3] * inv_samples).clamp(0.0, 255.0) as u8;
                        out_row[x * 4 + 1] =
                            (acc_row[x * 3 + 1] * inv_samples).clamp(0.0, 255.0) as u8;
                        out_row[x * 4 + 2] =
                            (acc_row[x * 3 + 2] * inv_samples).clamp(0.0, 255.0) as u8;
                        out_row[x * 4 + 3] = 255;
                    }
                }
            });

        if params.vignette_enabled && params.vignette_amount > 0.01 {
            apply_vignette(
                &mut out,
                width,
                height,
                params.vignette_amount as f32,
                params.vignette_softness as f32,
            );
        }

        return Some(out);
    }

    Some(render_single_pass(
        progress_time,
        starless_image,
        stars,
        params,
        true,
    ))
}

fn render_single_pass(
    progress_time: f64,
    starless_image: Option<&RgbaImage>,
    stars: &[ExtractedStar],
    params: &RenderParams,
    include_vignette: bool,
) -> Vec<u8> {
    let width = params.output_width as usize;
    let height = params.output_height as usize;

    let t = calculate_eased_time(progress_time, params.easing, params.speed_curve);

    let start_center = match params.start_view_mode {
        StartViewMode::FullImage => [0.5, 0.5],
        StartViewMode::Custom => params.start_center,
    };
    let start_zoom = match params.start_view_mode {
        StartViewMode::FullImage => 1.0,
        StartViewMode::Custom => 1.0 / params.start_width.max(0.1),
    };

    let (end_center, end_zoom) = match params.end_view_mode {
        EndViewMode::FocalPointZoom => (params.focal_point, params.target_zoom),
        EndViewMode::ZoomToCrop => (params.crop_center, 1.0 / params.crop_width.max(0.1)),
    };

    let mut cam_x = start_center[0] + t * (end_center[0] - start_center[0]);
    let mut cam_y = start_center[1] + t * (end_center[1] - start_center[1]);
    let zoom = start_zoom + t * (end_zoom - start_zoom);

    let roll_rad = (params.camera_roll_deg * PI / 180.0) * t;
    let cos_roll = roll_rad.cos();
    let sin_roll = roll_rad.sin();

    let drift_rad = params.drift_direction_deg * PI / 180.0;
    let drift_x = (params.drift_percent / 100.0) * drift_rad.cos() * t;
    let drift_y = (params.drift_percent / 100.0) * drift_rad.sin() * t;

    let out_aspect = width as f64 / height as f64;
    let (ref_w, ref_h) = if let Some(img) = starless_image {
        (img.width as f64, img.height as f64)
    } else if let Some(first) = stars.first() {
        (first.source_image_width, first.source_image_height)
    } else {
        (width as f64, height as f64)
    };
    let ref_aspect = ref_w / ref_h.max(1.0);

    let (base_w, base_h) = if ref_aspect > out_aspect {
        let bh = height as f64;
        (bh * ref_aspect, bh)
    } else {
        let bw = width as f64;
        (bw, bw / ref_aspect)
    };

    let draw_w = base_w * zoom;
    let draw_h = base_h * zoom;

    if params.auto_constrain_framing && roll_rad.abs() < 0.001 {
        let half_vis_u = (width as f64 / (2.0 * draw_w)).min(0.5);
        let half_vis_v = (height as f64 / (2.0 * draw_h)).min(0.5);
        cam_x = cam_x.clamp(half_vis_u, 1.0 - half_vis_u);
        cam_y = cam_y.clamp(half_vis_v, 1.0 - half_vis_v);
    }

    let cx = width as f64 * 0.5;
    let cy = height as f64 * 0.5;

    let mut frame = vec![0u8; width * height * 4];

    // 1. Render Nebula (starless background) in parallel per row
    if let Some(nebula) = starless_image {
        let nw = nebula.width as f64;
        let nh = nebula.height as f64;
        let nw_i = nebula.width as i32;
        let nh_i = nebula.height as i32;
        let neb_pixels = &nebula.pixels;
        let brightness = params.nebula_brightness.clamp(0.0, 3.0) as f32;
        let inv_draw_w = 1.0 / draw_w;
        let inv_draw_h = 1.0 / draw_h;
        let cam_u = cam_x + drift_x;
        let cam_v = cam_y + drift_y;

        let outside_rgb = match params.outside_image_mode {
            OutsideImageMode::Black => [0.0_f32, 0.0, 0.0],
            OutsideImageMode::BackgroundColor => [
                (nebula.edge_color[0] * brightness).clamp(0.0, 1.0),
                (nebula.edge_color[1] * brightness).clamp(0.0, 1.0),
                (nebula.edge_color[2] * brightness).clamp(0.0, 1.0),
            ],
        };
        let soft_margin = (params.edge_softness / 100.0).clamp(0.0, 0.25);

        frame
            .par_chunks_exact_mut(width * 4)
            .enumerate()
            .for_each(|(py, row)| {
                let dy = py as f64 + 0.5 - cy;
                for px in 0..width {
                    let dx = px as f64 + 0.5 - cx;

                    // Inverse rotation: screen -> unrotated local coordinates
                    let lx = dx * cos_roll - dy * sin_roll;
                    let ly = dx * sin_roll + dy * cos_roll;

                    let u = lx * inv_draw_w + cam_u;
                    let v = ly * inv_draw_h + cam_v;

                    let (mut r, mut g, mut b) = if (0.0..=1.0).contains(&u)
                        && (0.0..=1.0).contains(&v)
                    {
                        let fx = u * (nw - 1.0);
                        let fy = v * (nh - 1.0);
                        let x0 = (fx.floor() as i32).clamp(0, nw_i - 1);
                        let y0 = (fy.floor() as i32).clamp(0, nh_i - 1);
                        let x1 = (x0 + 1).min(nw_i - 1);
                        let y1 = (y0 + 1).min(nh_i - 1);
                        let tx = (fx - x0 as f64) as f32;
                        let ty = (fy - y0 as f64) as f32;

                        let i00 = ((y0 as usize) * (nw_i as usize) + (x0 as usize)) * 4;
                        let i10 = ((y0 as usize) * (nw_i as usize) + (x1 as usize)) * 4;
                        let i01 = ((y1 as usize) * (nw_i as usize) + (x0 as usize)) * 4;
                        let i11 = ((y1 as usize) * (nw_i as usize) + (x1 as usize)) * 4;

                        let w00 = (1.0 - tx) * (1.0 - ty);
                        let w10 = tx * (1.0 - ty);
                        let w01 = (1.0 - tx) * ty;
                        let w11 = tx * ty;

                        let sr = (neb_pixels[i00] as f32 * w00
                            + neb_pixels[i10] as f32 * w10
                            + neb_pixels[i01] as f32 * w01
                            + neb_pixels[i11] as f32 * w11)
                            / 255.0;
                        let sg = (neb_pixels[i00 + 1] as f32 * w00
                            + neb_pixels[i10 + 1] as f32 * w10
                            + neb_pixels[i01 + 1] as f32 * w01
                            + neb_pixels[i11 + 1] as f32 * w11)
                            / 255.0;
                        let sb = (neb_pixels[i00 + 2] as f32 * w00
                            + neb_pixels[i10 + 2] as f32 * w10
                            + neb_pixels[i01 + 2] as f32 * w01
                            + neb_pixels[i11 + 2] as f32 * w11)
                            / 255.0;

                        let mut cr = (sr * brightness).clamp(0.0, 1.0);
                        let mut cg = (sg * brightness).clamp(0.0, 1.0);
                        let mut cb = (sb * brightness).clamp(0.0, 1.0);

                        if soft_margin > 0.0001 {
                            let edge_dist = u.min(1.0 - u).min(v).min(1.0 - v);
                            if edge_dist < soft_margin {
                                let blend = (edge_dist / soft_margin) as f32;
                                cr = outside_rgb[0] * (1.0 - blend) + cr * blend;
                                cg = outside_rgb[1] * (1.0 - blend) + cg * blend;
                                cb = outside_rgb[2] * (1.0 - blend) + cb * blend;
                            }
                        }

                        (cr, cg, cb)
                    } else {
                        (outside_rgb[0], outside_rgb[1], outside_rgb[2])
                    };

                    r = r.clamp(0.0, 1.0);
                    g = g.clamp(0.0, 1.0);
                    b = b.clamp(0.0, 1.0);
                    let dst = px * 4;
                    row[dst] = (r * 255.0).round() as u8;
                    row[dst + 1] = (g * 255.0).round() as u8;
                    row[dst + 2] = (b * 255.0).round() as u8;
                    row[dst + 3] = 255;
                }
            });
    } else {
        // Fill alpha = 255 for pure black background
        frame
            .par_chunks_exact_mut(width * 4)
            .for_each(|row| {
                for px in 0..width {
                    row[px * 4 + 3] = 255;
                }
            });
    }

    // 2. Render 3D Stars
    let max_z = 1.0_f64;
    let min_z = params.nearest_star_dist.max(0.01);
    let margin = 80.0_f64;
    let half_w = width as f64 * 0.5 + margin;
    let half_h = height as f64 * 0.5 + margin;

    for star in stars {
        let (alpha, growth_mult, bright_mult, star_parallax, near_factor) =
            if star.pass_progress >= 0.0 {
                let pass_time = star.pass_progress;
                let initial_z = (pass_time * (max_z - min_z) + min_z).max(0.05);
                let delta_z = progress_time * (max_z - min_z);
                let current_z = initial_z - delta_z;

                if current_z <= 0.005 {
                    continue;
                }

                let perspective_ratio = initial_z / current_z.max(0.01);
                let alpha = if current_z < 0.08 {
                    (current_z / 0.08).max(0.0)
                } else {
                    1.0
                };

                let nearness = ((initial_z - current_z) / (initial_z - min_z).max(0.001))
                    .clamp(0.0, 1.0);
                let near_factor = nearness.powf(1.8);
                let growth_mult =
                    (1.0 + near_factor * params.star_growth * 2.2).min(params.max_growth);
                let bright_mult = 1.0 + near_factor * params.near_brightening * 1.5;
                let star_parallax =
                    1.0 + (perspective_ratio - 1.0) * (0.35 + 0.65 * (1.0 - star.depth));

                (alpha, growth_mult, bright_mult, star_parallax, near_factor)
            } else {
                let bg_factor = (params.bg_star_motion_percent / 100.0) * 0.12;
                let star_parallax = 1.0 + (zoom - 1.0) * bg_factor;
                (1.0, 1.0, 1.0, star_parallax, 0.0)
            };

        let rel_x = star.x - (cam_x + drift_x);
        let rel_y = star.y - (cam_y + drift_y);

        let parallax_scale = 1.0 + (star_parallax - 1.0) * 0.35;
        let local_x = rel_x * base_w * zoom * parallax_scale;
        let local_y = rel_y * base_h * zoom * parallax_scale;

        // Apply camera roll to star position
        let rot_x = local_x * cos_roll + local_y * sin_roll;
        let rot_y = -local_x * sin_roll + local_y * cos_roll;

        if rot_x < -half_w || rot_x > half_w || rot_y < -half_h || rot_y > half_h {
            continue;
        }

        let screen_x = cx + rot_x;
        let screen_y = cy + rot_y;

        let mut brightness = star.brightness * bright_mult * alpha * params.stars_brightness;
        if params.twinkle_enabled {
            let tw = (progress_time * params.twinkle_speed * 20.0 + star.phase).sin();
            brightness *= 1.0 + tw * params.twinkle_amount * 0.8;
        }
        brightness = brightness.clamp(0.02, 2.5);

        let source_w = if star.source_image_width > 0.0 {
            star.source_image_width
        } else {
            width as f64
        };
        let natural_scale = base_w / source_w;
        let zoom_boost = if zoom > 1.0 {
            (1.0 + (zoom - 1.0) * 0.06).min(1.3)
        } else {
            1.0
        };
        let raw_size =
            star.sprite_width.max(star.sprite_height) * natural_scale * growth_mult * zoom_boost;
        let uniform_scale = raw_size.max(2.0) / raw_size.max(0.001);
        let draw_w = star.sprite_width * natural_scale * growth_mult * zoom_boost * uniform_scale;
        let draw_h = star.sprite_height * natural_scale * growth_mult * zoom_boost * uniform_scale;

        let sr = star.red as f32;
        let sg = star.green as f32;
        let sb = star.blue as f32;

        // Motion trails
        if params.motion_trails_enabled && near_factor > 0.3 {
            let trail_len = params.motion_trail_length
                * near_factor
                * 35.0
                * (1.0 + (zoom - 1.0) * 0.5);
            let len = rot_x.hypot(rot_y);
            if len > 1.0 && trail_len > 0.5 {
                let ux = (rot_x / len) * trail_len;
                let uy = (rot_y / len) * trail_len;
                let line_width = (draw_w * 0.18).max(1.0) as f32;
                let fade_factor = (params.motion_trail_fade / 0.5).clamp(0.2, 2.0);
                let trail_alpha = (alpha
                    * params.motion_trail_intensity
                    * near_factor
                    * 0.8
                    * fade_factor.min(1.2))
                .clamp(0.0, 1.0) as f32;

                draw_screen_trail(
                    &mut frame,
                    width,
                    height,
                    screen_x as f32,
                    screen_y as f32,
                    (screen_x - ux) as f32,
                    (screen_y - uy) as f32,
                    line_width,
                    [sr, sg, sb],
                    trail_alpha,
                );
            }
        }

        // Depth-dependent soft glow
        if params.glow_enabled && near_factor > 0.25 {
            let glow_r = (draw_w * (0.5 + params.glow_size * 0.6)) as f32;
            let glow_alpha =
                (alpha * params.glow_strength * 0.25 * near_factor).clamp(0.0, 1.0) as f32;
            draw_screen_radial_glow(
                &mut frame,
                width,
                height,
                screen_x as f32,
                screen_y as f32,
                glow_r,
                [sr, sg, sb],
                glow_alpha,
            );
        }

        // Draw authentic photographic star sprite with circular clipping + screen blend
        let star_alpha = (alpha * brightness).min(1.0) as f32;
        if let Some(ref sprite) = star.sprite {
            blit_star_sprite_screen(
                &mut frame,
                width,
                height,
                sprite,
                screen_x as f32,
                screen_y as f32,
                draw_w as f32,
                draw_h as f32,
                star_alpha,
            );

            if brightness > 1.2 {
                let boost = ((brightness - 1.2) * 0.5).min(0.6) as f32;
                blit_star_sprite_screen(
                    &mut frame,
                    width,
                    height,
                    sprite,
                    screen_x as f32,
                    screen_y as f32,
                    draw_w as f32,
                    draw_h as f32,
                    boost,
                );
            }
        } else {
            draw_screen_radial_glow(
                &mut frame,
                width,
                height,
                screen_x as f32,
                screen_y as f32,
                (draw_w * 0.5) as f32,
                [sr, sg, sb],
                star_alpha,
            );
        }
    }

    // 3. Vignette Effect
    if include_vignette && params.vignette_enabled && params.vignette_amount > 0.01 {
        apply_vignette(
            &mut frame,
            width,
            height,
            params.vignette_amount as f32,
            params.vignette_softness as f32,
        );
    }

    frame
}

#[inline]
fn screen_blend_pixel(frame: &mut [u8], idx: usize, sr: f32, sg: f32, sb: f32) {
    let dr = frame[idx] as f32 / 255.0;
    let dg = frame[idx + 1] as f32 / 255.0;
    let db = frame[idx + 2] as f32 / 255.0;

    let or = dr + sr - dr * sr;
    let og = dg + sg - dg * sg;
    let ob = db + sb - db * sb;

    frame[idx] = (or.clamp(0.0, 1.0) * 255.0).round() as u8;
    frame[idx + 1] = (og.clamp(0.0, 1.0) * 255.0).round() as u8;
    frame[idx + 2] = (ob.clamp(0.0, 1.0) * 255.0).round() as u8;
}

#[allow(clippy::too_many_arguments)]
fn blit_star_sprite_screen(
    frame: &mut [u8],
    width: usize,
    height: usize,
    sprite: &StarSprite,
    cx: f32,
    cy: f32,
    draw_w: f32,
    draw_h: f32,
    alpha: f32,
) {
    if alpha <= 0.001 || draw_w < 0.5 || draw_h < 0.5 {
        return;
    }

    let half_w = draw_w * 0.5;
    let half_h = draw_h * 0.5;

    let min_x = ((cx - half_w).floor() as i32).max(0) as usize;
    let max_x = ((cx + half_w).ceil() as i32).min(width as i32 - 1);
    let min_y = ((cy - half_h).floor() as i32).max(0) as usize;
    let max_y = ((cy + half_h).ceil() as i32).min(height as i32 - 1);

    if max_x < min_x as i32 || max_y < min_y as i32 {
        return;
    }

    let sw = sprite.width as f32;
    let sh = sprite.height as f32;
    let sw_i = sprite.width as i32;
    let sh_i = sprite.height as i32;
    let sp = &sprite.pixels;

    let inv_half_w = 1.0 / half_w.max(0.001);
    let inv_half_h = 1.0 / half_h.max(0.001);

    for py in min_y..=(max_y as usize) {
        let ny = (py as f32 + 0.5 - cy) * inv_half_h;
        let ny2 = ny * ny;
        if ny2 >= 1.0 {
            continue;
        }
        let v = (ny * 0.5 + 0.5) * (sh - 1.0);
        let y0 = (v.floor() as i32).clamp(0, sh_i - 1);
        let y1 = (y0 + 1).min(sh_i - 1);
        let ty = v - y0 as f32;

        let row_base = py * width;
        for px in min_x..=(max_x as usize) {
            let nx = (px as f32 + 0.5 - cx) * inv_half_w;
            if nx * nx + ny2 >= 1.0 {
                continue;
            }

            let u = (nx * 0.5 + 0.5) * (sw - 1.0);
            let x0 = (u.floor() as i32).clamp(0, sw_i - 1);
            let x1 = (x0 + 1).min(sw_i - 1);
            let tx = u - x0 as f32;

            let i00 = ((y0 as usize) * (sw_i as usize) + (x0 as usize)) * 4;
            let i10 = ((y0 as usize) * (sw_i as usize) + (x1 as usize)) * 4;
            let i01 = ((y1 as usize) * (sw_i as usize) + (x0 as usize)) * 4;
            let i11 = ((y1 as usize) * (sw_i as usize) + (x1 as usize)) * 4;

            let w00 = (1.0 - tx) * (1.0 - ty);
            let w10 = tx * (1.0 - ty);
            let w01 = (1.0 - tx) * ty;
            let w11 = tx * ty;

            // Premultiplied RGB from sprite scaled by star alpha
            let sr = ((sp[i00] as f32 * w00
                + sp[i10] as f32 * w10
                + sp[i01] as f32 * w01
                + sp[i11] as f32 * w11)
                / 255.0)
                * alpha;
            let sg = ((sp[i00 + 1] as f32 * w00
                + sp[i10 + 1] as f32 * w10
                + sp[i01 + 1] as f32 * w01
                + sp[i11 + 1] as f32 * w11)
                / 255.0)
                * alpha;
            let sb = ((sp[i00 + 2] as f32 * w00
                + sp[i10 + 2] as f32 * w10
                + sp[i01 + 2] as f32 * w01
                + sp[i11 + 2] as f32 * w11)
                / 255.0)
                * alpha;

            if sr + sg + sb <= 0.001 {
                continue;
            }

            let dst = (row_base + px) * 4;
            screen_blend_pixel(frame, dst, sr.min(1.0), sg.min(1.0), sb.min(1.0));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_screen_radial_glow(
    frame: &mut [u8],
    width: usize,
    height: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    color: [f32; 3],
    alpha: f32,
) {
    if radius < 0.5 || alpha <= 0.001 {
        return;
    }

    let min_x = ((cx - radius).floor() as i32).max(0) as usize;
    let max_x = ((cx + radius).ceil() as i32).min(width as i32 - 1);
    let min_y = ((cy - radius).floor() as i32).max(0) as usize;
    let max_y = ((cy + radius).ceil() as i32).min(height as i32 - 1);

    if max_x < min_x as i32 || max_y < min_y as i32 {
        return;
    }

    let r2 = radius * radius;
    let inv_r = 1.0 / radius;

    for py in min_y..=(max_y as usize) {
        let dy = py as f32 + 0.5 - cy;
        let dy2 = dy * dy;
        let row_base = py * width;
        for px in min_x..=(max_x as usize) {
            let dx = px as f32 + 0.5 - cx;
            let dist2 = dx * dx + dy2;
            if dist2 >= r2 {
                continue;
            }
            let falloff = 1.0 - dist2.sqrt() * inv_r;
            let a = alpha * falloff;
            let dst = (row_base + px) * 4;
            screen_blend_pixel(frame, dst, color[0] * a, color[1] * a, color[2] * a);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_screen_trail(
    frame: &mut [u8],
    width: usize,
    height: usize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    line_width: f32,
    color: [f32; 3],
    alpha: f32,
) {
    if alpha <= 0.001 {
        return;
    }
    let half_w = (line_width * 0.5).max(0.75);
    let min_x = (x0.min(x1) - half_w - 1.0).floor().max(0.0) as usize;
    let max_x = (x0.max(x1) + half_w + 1.0).ceil().min((width - 1) as f32) as i32;
    let min_y = (y0.min(y1) - half_w - 1.0).floor().max(0.0) as usize;
    let max_y = (y0.max(y1) + half_w + 1.0).ceil().min((height - 1) as f32) as i32;

    if max_x < min_x as i32 || max_y < min_y as i32 {
        return;
    }

    let vx = x1 - x0;
    let vy = y1 - y0;
    let len2 = (vx * vx + vy * vy).max(0.0001);

    for py in min_y..=(max_y as usize) {
        let fy = py as f32 + 0.5;
        let row_base = py * width;
        for px in min_x..=(max_x as usize) {
            let fx = px as f32 + 0.5;
            let proj = (((fx - x0) * vx + (fy - y0) * vy) / len2).clamp(0.0, 1.0);
            let near_x = x0 + proj * vx;
            let near_y = y0 + proj * vy;
            let dist = (fx - near_x).hypot(fy - near_y);
            if dist >= half_w {
                continue;
            }
            // Soft cross-section + taper toward tail (proj = 1.0)
            let radial = 1.0 - dist / half_w;
            let along = 1.0 - proj * 0.85;
            let a = alpha * radial * along;
            let dst = (row_base + px) * 4;
            screen_blend_pixel(frame, dst, color[0] * a, color[1] * a, color[2] * a);
        }
    }
}

fn apply_vignette(frame: &mut [u8], width: usize, height: usize, amount: f32, softness: f32) {
    let max_radius = ((width as f32).hypot(height as f32)) * 0.5;
    let start_radius = max_radius * (1.0 - softness * 0.7);
    let span = (max_radius - start_radius).max(1.0);
    let cx = width as f32 * 0.5;
    let cy = height as f32 * 0.5;
    let max_dark = (amount * 0.85).clamp(0.0, 0.95);

    frame
        .par_chunks_exact_mut(width * 4)
        .enumerate()
        .for_each(|(py, row)| {
            let dy = py as f32 + 0.5 - cy;
            let dy2 = dy * dy;
            for px in 0..width {
                let dx = px as f32 + 0.5 - cx;
                let r = (dx * dx + dy2).sqrt();
                if r > start_radius {
                    let t = ((r - start_radius) / span).clamp(0.0, 1.0);
                    let factor = 1.0 - t * max_dark;
                    let dst = px * 4;
                    row[dst] = (row[dst] as f32 * factor).round() as u8;
                    row[dst + 1] = (row[dst + 1] as f32 * factor).round() as u8;
                    row[dst + 2] = (row[dst + 2] as f32 * factor).round() as u8;
                }
            }
        });
}

/// Exact port of `calculateEasedTime` from `StarEngine.swift`.
pub fn calculate_eased_time(progress: f64, easing: MotionEasing, curve: f64) -> f64 {
    let mut t = progress.clamp(0.0, 1.0);

    match easing {
        MotionEasing::Linear => {}
        MotionEasing::Cinematic => {
            t = 1.0 - (1.0 - t).powf(2.5);
        }
        MotionEasing::Smooth => {
            t = if t < 0.5 {
                2.0 * t * t
            } else {
                -1.0 + (4.0 - 2.0 * t) * t
            };
        }
        MotionEasing::Decelerating => {
            t = t * (2.0 - t);
        }
    }

    if curve.abs() > 0.01 {
        let p = curve / 100.0;
        if p > 0.0 {
            let exponent = 1.0 + p * 2.5;
            t = t.powf(exponent);
        } else {
            let exponent = 1.0 / (1.0 - p * 2.5);
            t = t.powf(exponent);
        }
    }

    t.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_boundaries_and_monotonicity() {
        for easing in MotionEasing::ALL {
            for curve in [-100.0, 0.0, 50.0, 100.0] {
                let start = calculate_eased_time(0.0, easing, curve);
                let mid = calculate_eased_time(0.5, easing, curve);
                let end = calculate_eased_time(1.0, easing, curve);
                assert!((start - 0.0).abs() < 1e-6);
                assert!((end - 1.0).abs() < 1e-6);
                assert!(mid >= start && mid <= end);
            }
        }
    }

    #[test]
    fn star_extraction_and_rendering_pipeline() {
        // Synthetic 128x128 stars image with 3 bright Gaussian-like stars
        let w = 128u32;
        let h = 128u32;
        let mut star_px = vec![0u8; (w * h * 4) as usize];
        for i in 0..(w * h) as usize {
            star_px[i * 4 + 3] = 255;
        }
        let centers = [(32i32, 32i32), (64, 64), (96, 80)];
        for &(cx, cy) in &centers {
            for y in (cy - 4)..=(cy + 4) {
                for x in (cx - 4)..=(cx + 4) {
                    let d2 = ((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f64;
                    let v = (255.0 * (-d2 / 3.0).exp()).round() as u8;
                    let idx = ((y as u32 * w + x as u32) * 4) as usize;
                    star_px[idx] = v;
                    star_px[idx + 1] = v;
                    star_px[idx + 2] = v;
                }
            }
        }
        let stars_img = RgbaImage::new(w, h, star_px);
        let extracted = extract_stars(&stars_img, 0.5, 1000, StarDepthOrder::Random, 0.55, 0.7);
        assert_eq!(extracted.len(), 3, "should detect all 3 synthetic stars");

        let nebula_img = RgbaImage::new(w, h, vec![40, 20, 60, 255].repeat((w * h) as usize));
        let params = RenderParams {
            output_width: 160,
            output_height: 120,
            fps: 30,
            duration: 5.0,
            nebula_brightness: 1.0,
            stars_brightness: 1.0,
            start_view_mode: StartViewMode::FullImage,
            start_center: [0.5, 0.5],
            start_width: 0.6,
            edge_softness: 2.0,
            outside_image_mode: OutsideImageMode::BackgroundColor,
            end_view_mode: EndViewMode::FocalPointZoom,
            focal_point: [0.5, 0.5],
            target_zoom: 2.5,
            crop_center: [0.5, 0.5],
            crop_width: 0.4,
            auto_constrain_framing: true,
            easing: MotionEasing::Cinematic,
            speed_curve: -100.0,
            camera_roll_deg: 10.0,
            drift_percent: 5.0,
            drift_direction_deg: 45.0,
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

        // At t = 0.0 (start of flight), zoom = 1.0 and no star has passed the camera yet,
        // so all 3 bright stars are guaranteed to be visible on top of the r=40 nebula.
        let frame_start = render_frame(0.0, Some(&nebula_img), &extracted, &params)
            .expect("rendered start frame");
        assert_eq!(frame_start.len(), 160 * 120 * 4);
        assert!(frame_start.iter().step_by(4).any(|&r| r > 40));

        // Also exercise mid-flight rendering with zoom, roll, drift, trails, glow, twinkle & vignette.
        let frame_mid = render_frame(0.5, Some(&nebula_img), &extracted, &params)
            .expect("rendered mid frame");
        assert_eq!(frame_mid.len(), 160 * 120 * 4);
        assert!(frame_mid.iter().step_by(4).any(|&r| r > 0));
    }
}
