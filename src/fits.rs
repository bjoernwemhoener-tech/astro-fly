use crate::models::RgbaImage;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
pub enum FitsError {
    InvalidHeader,
    UnsupportedBitpix(i32),
    UnsupportedDimensions(usize),
    DataTruncated,
}

impl fmt::Display for FitsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FitsError::InvalidHeader => write!(f, "Ungültiger oder fehlender FITS-Header."),
            FitsError::UnsupportedBitpix(b) => {
                write!(f, "Nicht unterstütztes BITPIX-Format: {}.", b)
            }
            FitsError::UnsupportedDimensions(d) => {
                write!(f, "Nicht unterstützte Dimensionen (NAXIS = {}).", d)
            }
            FitsError::DataTruncated => {
                write!(f, "Die FITS-Datei ist unvollständig oder beschädigt.")
            }
        }
    }
}

impl std::error::Error for FitsError {}

#[allow(dead_code)]
pub struct FitsImage {
    pub width: u32,
    pub height: u32,
    pub channels: usize,
    pub image: RgbaImage,
}

pub fn parse_fits(data: &[u8]) -> Result<FitsImage, FitsError> {
    if data.len() < 2880 {
        return Err(FitsError::InvalidHeader);
    }

    let mut header: HashMap<String, String> = HashMap::new();
    let mut offset = 0usize;
    let mut found_end = false;

    while offset + 80 <= data.len() {
        let card_bytes = &data[offset..offset + 80];
        offset += 80;

        let card_str = match std::str::from_utf8(card_bytes) {
            Ok(s) => s,
            Err(_) => continue,
        };

        let key = card_str[..8.min(card_str.len())].trim();
        if key == "END" {
            found_end = true;
            break;
        }

        if let Some((lhs, rhs)) = card_str.split_once('=') {
            let k = lhs.trim().to_string();
            let val_part = rhs.split('/').next().unwrap_or("").trim();
            let v = val_part.replace('\'', "").trim().to_string();
            header.insert(k, v);
        }
    }

    if !found_end {
        return Err(FitsError::InvalidHeader);
    }

    // Align offset to next 2880-byte boundary
    let remainder = offset % 2880;
    if remainder != 0 {
        offset += 2880 - remainder;
    }

    let bitpix: i32 = header
        .get("BITPIX")
        .and_then(|s| s.parse().ok())
        .ok_or(FitsError::InvalidHeader)?;
    let naxis: usize = header
        .get("NAXIS")
        .and_then(|s| s.parse().ok())
        .ok_or(FitsError::InvalidHeader)?;
    let width: usize = header
        .get("NAXIS1")
        .and_then(|s| s.parse().ok())
        .ok_or(FitsError::InvalidHeader)?;
    let height: usize = header
        .get("NAXIS2")
        .and_then(|s| s.parse().ok())
        .ok_or(FitsError::InvalidHeader)?;

    if width == 0 || height == 0 {
        return Err(FitsError::InvalidHeader);
    }

    let channels = if naxis >= 3 {
        let naxis3: usize = header
            .get("NAXIS3")
            .and_then(|s| s.parse().ok())
            .ok_or(FitsError::UnsupportedDimensions(naxis))?;
        naxis3.clamp(1, 3)
    } else if naxis == 2 {
        1
    } else {
        return Err(FitsError::UnsupportedDimensions(naxis));
    };

    if !matches!(bitpix, 8 | 16 | 32 | -32 | -64) {
        return Err(FitsError::UnsupportedBitpix(bitpix));
    }

    let bzero: f64 = header
        .get("BZERO")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    let bscale: f64 = header
        .get("BSCALE")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);

    let pixel_count = width
        .checked_mul(height)
        .ok_or(FitsError::DataTruncated)?;
    let bytes_per_pixel = (bitpix.unsigned_abs() as usize) / 8;
    let total_data_bytes = pixel_count
        .checked_mul(channels)
        .and_then(|v| v.checked_mul(bytes_per_pixel))
        .ok_or(FitsError::DataTruncated)?;

    if offset + total_data_bytes > data.len() {
        return Err(FitsError::DataTruncated);
    }

    let payload = &data[offset..offset + total_data_bytes];
    let mut rgb_pixels = vec![255u8; pixel_count * 4];

    for c in 0..channels {
        let channel_byte_offset = c * pixel_count * bytes_per_pixel;
        let channel_slice = &payload[channel_byte_offset..];

        for y in 0..height {
            // FITS row 0 is bottom
            let target_y = height - 1 - y;
            for x in 0..width {
                let src_idx = y * width + x;
                let dst_idx = (target_y * width + x) * 4;

                let normalized_val: f64 = match bitpix {
                    8 => {
                        let raw = channel_slice[src_idx];
                        (raw as f64 * bscale + bzero) / 255.0
                    }
                    16 => {
                        let b = src_idx * 2;
                        let raw = i16::from_be_bytes([channel_slice[b], channel_slice[b + 1]]);
                        (raw as f64 * bscale + bzero) / 65535.0
                    }
                    32 => {
                        let b = src_idx * 4;
                        let raw = i32::from_be_bytes([
                            channel_slice[b],
                            channel_slice[b + 1],
                            channel_slice[b + 2],
                            channel_slice[b + 3],
                        ]);
                        (raw as f64 * bscale + bzero) / 4_294_967_295.0
                    }
                    -32 => {
                        let b = src_idx * 4;
                        let raw = f32::from_be_bytes([
                            channel_slice[b],
                            channel_slice[b + 1],
                            channel_slice[b + 2],
                            channel_slice[b + 3],
                        ]);
                        raw as f64 * bscale + bzero
                    }
                    -64 => {
                        let b = src_idx * 8;
                        let raw = f64::from_be_bytes([
                            channel_slice[b],
                            channel_slice[b + 1],
                            channel_slice[b + 2],
                            channel_slice[b + 3],
                            channel_slice[b + 4],
                            channel_slice[b + 5],
                            channel_slice[b + 6],
                            channel_slice[b + 7],
                        ]);
                        raw * bscale + bzero
                    }
                    _ => unreachable!(),
                };

                let clamped = (normalized_val.clamp(0.0, 1.0) * 255.0) as u8;
                if channels == 1 {
                    rgb_pixels[dst_idx] = clamped;
                    rgb_pixels[dst_idx + 1] = clamped;
                    rgb_pixels[dst_idx + 2] = clamped;
                } else {
                    rgb_pixels[dst_idx + c] = clamped;
                }
            }
        }
    }

    Ok(FitsImage {
        width: width as u32,
        height: height as u32,
        channels,
        image: RgbaImage::new(width as u32, height as u32, rgb_pixels),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_card(content: &str) -> [u8; 80] {
        let mut buf = [b' '; 80];
        let bytes = content.as_bytes();
        let len = bytes.len().min(80);
        buf[..len].copy_from_slice(&bytes[..len]);
        buf
    }

    #[test]
    fn parses_8bit_grayscale_fits_and_flips_y() {
        let mut data = vec![b' '; 2880];
        let cards = [
            "SIMPLE  =                    T",
            "BITPIX  =                    8",
            "NAXIS   =                    2",
            "NAXIS1  =                    2",
            "NAXIS2  =                    2",
            "END",
        ];
        for (i, c) in cards.iter().enumerate() {
            data[i * 80..(i + 1) * 80].copy_from_slice(&make_card(c));
        }
        // FITS bottom row (y=0): [10, 20], top row (y=1): [100, 200]
        data.extend_from_slice(&[10, 20, 100, 200]);

        let fits = parse_fits(&data).expect("valid FITS");
        assert_eq!(fits.width, 2);
        assert_eq!(fits.height, 2);
        assert_eq!(fits.channels, 1);
        // Top-left pixel (0,0) in RGBA must come from FITS y=1, x=0 -> 100
        assert_eq!(fits.image.pixels[0], 100);
        assert_eq!(fits.image.pixels[4], 200);
        // Bottom-left pixel (0,1) must come from FITS y=0, x=0 -> 10
        assert_eq!(fits.image.pixels[8], 10);
        assert_eq!(fits.image.pixels[12], 20);
    }

    #[test]
    fn parses_float32_rgb_fits() {
        let mut data = vec![b' '; 2880];
        let cards = [
            "SIMPLE  =                    T",
            "BITPIX  =                  -32",
            "NAXIS   =                    3",
            "NAXIS1  =                    1",
            "NAXIS2  =                    1",
            "NAXIS3  =                    3",
            "END",
        ];
        for (i, c) in cards.iter().enumerate() {
            data[i * 80..(i + 1) * 80].copy_from_slice(&make_card(c));
        }
        // R=1.0, G=0.5, B=0.0
        data.extend_from_slice(&1.0_f32.to_be_bytes());
        data.extend_from_slice(&0.5_f32.to_be_bytes());
        data.extend_from_slice(&0.0_f32.to_be_bytes());

        let fits = parse_fits(&data).expect("valid float32 RGB FITS");
        assert_eq!(fits.image.pixels[0], 255);
        assert!((fits.image.pixels[1] as i32 - 127).abs() <= 1);
        assert_eq!(fits.image.pixels[2], 0);
        assert_eq!(fits.image.pixels[3], 255);
    }
}
