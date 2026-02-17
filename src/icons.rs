//! # Icons Module
//!
//! Handles embedding and rendering of OS icons using the `tinybmp` crate.
//! Icons are baked directly into the binary for zero-latency access.

use slint::{Image, SharedPixelBuffer, Rgba8Pixel};

/// Embedded icon data
const BYTES_WINDOWS: &[u8] = include_bytes!("../assets/windows.bmp");
const BYTES_GARUDA: &[u8] = include_bytes!("../assets/garuda.bmp");
const BYTES_LINUX: &[u8] = include_bytes!("../assets/linux.bmp");
const BYTES_REBOOT: &[u8] = include_bytes!("../assets/reboot.bmp");
const BYTES_FALLBACK: &[u8] = include_bytes!("../assets/fallback.bmp");

/// Available OS Icon types
pub enum IconType {
    Windows,
    Garuda,
    Linux,
    Reboot,
    Fallback,
}

impl IconType {
    fn get_bytes(&self) -> &[u8] {
        match self {
            Self::Windows => BYTES_WINDOWS,
            Self::Garuda => BYTES_GARUDA,
            Self::Linux => BYTES_LINUX,
            Self::Reboot => BYTES_REBOOT,
            Self::Fallback => BYTES_FALLBACK,
        }
    }
}

pub fn get_icon(icon_type: IconType) -> Image {
    let bytes = icon_type.get_bytes();
    
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Image::default();
    }

    let data_offset = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let width = u32::from_le_bytes(bytes[18..22].try_into().unwrap());
    let height = u32::from_le_bytes(bytes[22..26].try_into().unwrap());
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().unwrap());

    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let pixels = buffer.make_mut_bytes();

    if bpp == 32 {
        // 32-bit BMP (Usually BGRA)
        let row_size = width * 4;
        for y in 0..height {
            let slint_y = height - 1 - y;
            let bmp_row_start = data_offset + (y as usize * row_size as usize);
            
            for x in 0..width {
                let bmp_idx = bmp_row_start + (x as usize * 4);
                let slint_idx = (slint_y as usize * width as usize + x as usize) * 4;
                
                if bmp_idx + 3 < bytes.len() && slint_idx + 3 < pixels.len() {
                    pixels[slint_idx]     = bytes[bmp_idx + 2]; // R
                    pixels[slint_idx + 1] = bytes[bmp_idx + 1]; // G
                    pixels[slint_idx + 2] = bytes[bmp_idx];     // B
                    pixels[slint_idx + 3] = bytes[bmp_idx + 3]; // A
                }
            }
        }
    } else if bpp == 24 {
        // 24-bit BMP (BGR)
        let row_size = ((width * 24 + 31) / 32) * 4;
        for y in 0..height {
            let slint_y = height - 1 - y;
            let bmp_row_start = data_offset + (y as usize * row_size as usize);
            
            for x in 0..width {
                let bmp_idx = bmp_row_start + (x as usize * 3);
                let slint_idx = (slint_y as usize * width as usize + x as usize) * 4;
                
                if bmp_idx + 2 < bytes.len() && slint_idx + 3 < pixels.len() {
                    pixels[slint_idx]     = bytes[bmp_idx + 2]; // R
                    pixels[slint_idx + 1] = bytes[bmp_idx + 1]; // G
                    pixels[slint_idx + 2] = bytes[bmp_idx];     // B
                    pixels[slint_idx + 3] = 255;                // A
                }
            }
        }
    } else {
        uefi::println!("MBL: Unsupported BPP: {}", bpp);
    }

    Image::from_rgba8(buffer)
}
