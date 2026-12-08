use crate::fits::parse_fits;
use crate::models::RgbaImage;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use tiff::decoder::{Decoder, DecodingResult};
use tiff::encoder::colortype::RGB16;
use tiff::encoder::TiffEncoder;
use tiff::ColorType;

/// Loads FITS, TIFF (8/16/32-bit float), PNG, JPEG and converts to RGBA8.
pub fn load_image(path: &Path) -> Result<RgbaImage, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unbekannt");

    if matches!(ext.as_str(), "fits" | "fit" | "fts") {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("Konnte FITS-Datei '{}' nicht lesen: {}", file_name, e))?;
        let fits = parse_fits(&bytes).map_err(|e| e.to_string())?;
        return Ok(fits.image);
    }

    if matches!(ext.as_str(), "tif" | "tiff") {
        if let Ok(img) = load_tiff_high_bitdepth(path) {
            return Ok(img);
        }
    }

    // Standard image formats (PNG, JPEG, TIFF fallback)
    if let Ok(dyn_img) = image::open(path) {
        let rgba = dyn_img.to_rgba8();
        let (w, h) = rgba.dimensions();
        return Ok(RgbaImage::new(w, h, rgba.into_raw()));
    }

    // FITS fallback if extension didn't match standard
    if let Ok(bytes) = std::fs::read(path) {
        if let Ok(fits) = parse_fits(&bytes) {
            return Ok(fits.image);
        }
    }

    Err(format!(
        "Konnte Bilddaten von '{}' nicht dekodieren.",
        file_name
    ))
}

fn load_tiff_high_bitdepth(path: &Path) -> Result<RgbaImage, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = Decoder::new(BufReader::new(file))
        .map_err(|e| e.to_string())?
        .with_limits(tiff::decoder::Limits::unlimited());

    let (width, height) = decoder.dimensions().map_err(|e| e.to_string())?;
    let color_type = decoder.colortype().map_err(|e| e.to_string())?;
    let result = decoder.read_image().map_err(|e| e.to_string())?;

    let channels = match color_type {
        ColorType::Gray(_) => 1usize,
        ColorType::GrayA(_) => 2,
        ColorType::RGB(_) => 3,
        ColorType::RGBA(_) => 4,
        _ => return Err("Nicht unterstützter TIFF-Farbraum".to_string()),
    };

    let pixel_count = (width as usize) * (height as usize);
    let mut rgba = vec![255u8; pixel_count * 4];

    match result {
        DecodingResult::U8(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| buf[idx]);
        }
        DecodingResult::U16(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                ((buf[idx] as u32 * 255 + 32767) / 65535) as u8
            });
        }
        DecodingResult::U32(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                ((buf[idx] as f64 / 4_294_967_295.0).clamp(0.0, 1.0) * 255.0) as u8
            });
        }
        DecodingResult::F32(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                (buf[idx].clamp(0.0, 1.0) * 255.0).round() as u8
            });
        }
        DecodingResult::F64(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                (buf[idx].clamp(0.0, 1.0) * 255.0).round() as u8
            });
        }
        DecodingResult::I16(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                (((buf[idx] as f64 + 32768.0) / 65535.0).clamp(0.0, 1.0) * 255.0) as u8
            });
        }
        DecodingResult::I32(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                (((buf[idx] as f64 + 2_147_483_648.0) / 4_294_967_295.0).clamp(0.0, 1.0) * 255.0)
                    as u8
            });
        }
        DecodingResult::I8(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                (buf[idx] as i16 + 128).clamp(0, 255) as u8
            });
        }
        DecodingResult::U64(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                ((buf[idx] as f64 / u64::MAX as f64).clamp(0.0, 1.0) * 255.0) as u8
            });
        }
        DecodingResult::I64(buf) => {
            fill_rgba(&mut rgba, pixel_count, channels, |idx| {
                (((buf[idx] as f64 - i64::MIN as f64) / u64::MAX as f64).clamp(0.0, 1.0) * 255.0)
                    as u8
            });
        }
    }

    Ok(RgbaImage::new(width, height, rgba))
}

#[inline]
fn fill_rgba<F>(rgba: &mut [u8], pixel_count: usize, channels: usize, sample: F)
where
    F: Fn(usize) -> u8,
{
    match channels {
        1 => {
            for i in 0..pixel_count {
                let v = sample(i);
                let d = i * 4;
                rgba[d] = v;
                rgba[d + 1] = v;
                rgba[d + 2] = v;
                rgba[d + 3] = 255;
            }
        }
        2 => {
            for i in 0..pixel_count {
                let v = sample(i * 2);
                let a = sample(i * 2 + 1);
                let d = i * 4;
                rgba[d] = v;
                rgba[d + 1] = v;
                rgba[d + 2] = v;
                rgba[d + 3] = a;
            }
        }
        3 => {
            for i in 0..pixel_count {
                let s = i * 3;
                let d = i * 4;
                rgba[d] = sample(s);
                rgba[d + 1] = sample(s + 1);
                rgba[d + 2] = sample(s + 2);
                rgba[d + 3] = 255;
            }
        }
        4 => {
            for i in 0..pixel_count {
                let s = i * 4;
                let d = i * 4;
                rgba[d] = sample(s);
                rgba[d + 1] = sample(s + 1);
                rgba[d + 2] = sample(s + 2);
                rgba[d + 3] = sample(s + 3);
            }
        }
        _ => {}
    }
}

/// Saves an RGBA8 buffer as 8-bit PNG.
pub fn save_rgba_as_png(width: u32, height: u32, pixels: &[u8], path: &Path) -> Result<(), String> {
    let img = image::RgbaImage::from_raw(width, height, pixels.to_vec())
        .ok_or_else(|| "Ungültige Bildgröße beim PNG-Speichern.".to_string())?;
    img.save_with_format(path, image::ImageFormat::Png)
        .map_err(|e| format!("PNG-Speicherfehler: {}", e))
}

/// Saves an RGBA8 buffer as 16-bit RGB TIFF (expanded cleanly to 16-bit per channel).
pub fn save_rgba_as_tiff16(
    width: u32,
    height: u32,
    pixels: &[u8],
    path: &Path,
) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("TIFF-Erstellungsfehler: {}", e))?;
    let mut encoder = TiffEncoder::new(file).map_err(|e| format!("TIFF-Encoder-Fehler: {}", e))?;
    let pixel_count = (width as usize) * (height as usize);
    let mut rgb16 = Vec::with_capacity(pixel_count * 3);
    for i in 0..pixel_count {
        let base = i * 4;
        rgb16.push((pixels[base] as u16) * 257);
        rgb16.push((pixels[base + 1] as u16) * 257);
        rgb16.push((pixels[base + 2] as u16) * 257);
    }
    encoder
        .write_image::<RGB16>(width, height, &rgb16)
        .map_err(|e| format!("TIFF-Schreibfehler: {}", e))
}
