//! # Icons Module
//!
//! Handles embedding and rendering of OS icons using the `tinybmp` crate.
//! Icons are baked directly into the binary for zero-latency access.

use tinybmp::Bmp;
use slint::{Image, SharedPixelBuffer, Rgb8Pixel};
use embedded_graphics::prelude::*;
use embedded_graphics::pixelcolor::Rgb888;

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

/// Converts an embedded BMP into a Slint Image.
/// This allows the UI to render the icons natively within the Slint layout.
pub fn get_icon(icon_type: IconType) -> Image {
    let bmp = match Bmp::<Rgb888>::from_slice(icon_type.get_bytes()) {
        Ok(b) => b,
        Err(_) => return Image::default(),
    };

    let width = bmp.as_raw().header().image_size.width;
    let height = bmp.as_raw().header().image_size.height;
    
    let mut buffer = SharedPixelBuffer::<Rgb8Pixel>::new(width, height);
    let pixels = buffer.make_mut_bytes();

    // Fill buffer from BMP. tinybmp pixels are iterators.
    for pixel in bmp.pixels() {
        let x = pixel.0.x as usize;
        let y = pixel.0.y as usize;
        let color = pixel.1;
        
        let idx = (y * width as usize + x) * 3;
        if idx + 2 < pixels.len() {
            pixels[idx] = color.r();
            pixels[idx + 1] = color.g();
            pixels[idx + 2] = color.b();
        }
    }

    Image::from_rgb8(buffer)
}
