//! # Icons Module
//!
//! Handles embedding and rendering of OS icons using manual BMP decoding.
//! Icons are baked directly into the binary via `include_bytes!` for
//! zero-latency access at runtime (no filesystem reads required).

use slint::{Image, SharedPixelBuffer, Rgba8Pixel};

// ---------------------------------------------------------------------------
// Embedded icon data (compile-time inclusion)
// ---------------------------------------------------------------------------
const BYTES_WINDOWS:  &[u8] = include_bytes!("../assets/windows.bmp");
const BYTES_GARUDA:   &[u8] = include_bytes!("../assets/garuda.bmp");
const BYTES_LINUX:    &[u8] = include_bytes!("../assets/linux.bmp");
const BYTES_REBOOT:   &[u8] = include_bytes!("../assets/reboot.bmp");
const BYTES_FALLBACK: &[u8] = include_bytes!("../assets/fallback.bmp");

// ---------------------------------------------------------------------------
// BMP Header Constants
// ---------------------------------------------------------------------------
/// Minimum valid BMP file size (header = 54 bytes).
const BMP_MIN_HEADER_SIZE: usize = 54;
/// BMP magic signature: "BM".
const BMP_SIGNATURE: &[u8; 2] = b"BM";
/// Byte range for the pixel data offset field.
const BMP_OFFSET_DATA:   core::ops::Range<usize> = 10..14;
/// Byte range for the image width field.
const BMP_OFFSET_WIDTH:  core::ops::Range<usize> = 18..22;
/// Byte range for the image height field.
const BMP_OFFSET_HEIGHT: core::ops::Range<usize> = 22..26;
/// Byte range for the bits-per-pixel field.
const BMP_OFFSET_BPP:    core::ops::Range<usize> = 28..30;

/// Available OS icon categories.
pub enum IconType {
    Windows,
    Garuda,
    Linux,
    Reboot,
    Fallback,
}

impl IconType {
    /// Returns the raw embedded bytes for this icon type.
    fn raw_bytes(&self) -> &'static [u8] {
        match self {
            Self::Windows  => BYTES_WINDOWS,
            Self::Garuda   => BYTES_GARUDA,
            Self::Linux    => BYTES_LINUX,
            Self::Reboot   => BYTES_REBOOT,
            Self::Fallback => BYTES_FALLBACK,
        }
    }
}

/// Decodes a BMP byte buffer into a Slint `Image`.
///
/// Supports 24-bit (BGR) and 32-bit (BGRA) uncompressed BMPs.
/// Returns `Image::default()` if the data is invalid or uses an
/// unsupported pixel format.
pub fn get_icon(icon_type: IconType) -> Image {
    let bytes = icon_type.raw_bytes();

    if bytes.len() < BMP_MIN_HEADER_SIZE || &bytes[0..2] != BMP_SIGNATURE {
        return Image::default();
    }

    let data_offset = u32::from_le_bytes(bytes[BMP_OFFSET_DATA].try_into().unwrap()) as usize;
    let width       = u32::from_le_bytes(bytes[BMP_OFFSET_WIDTH].try_into().unwrap());
    let height      = u32::from_le_bytes(bytes[BMP_OFFSET_HEIGHT].try_into().unwrap());
    let bpp         = u16::from_le_bytes(bytes[BMP_OFFSET_BPP].try_into().unwrap());

    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let pixels = buffer.make_mut_bytes();

    match bpp {
        32 => decode_bmp_rows(bytes, pixels, data_offset, width, height, width * 4, true),
        24 => {
            let row_stride = ((width * 24 + 31) / 32) * 4;
            decode_bmp_rows(bytes, pixels, data_offset, width, height, row_stride, false);
        }
        _ => {
            uefi::println!("MBL: Unsupported BMP bits-per-pixel: {}", bpp);
            return Image::default();
        }
    }

    Image::from_rgba8(buffer)
}

/// Unified row-by-row BMP-to-RGBA decoder.
///
/// BMP stores rows bottom-to-top, so we flip `y` during conversion.
/// When `has_alpha` is true, the fourth source byte is used as the alpha
/// channel; otherwise alpha is set to 255 (fully opaque).
fn decode_bmp_rows(
    src: &[u8],
    dst: &mut [u8],
    data_offset: usize,
    width: u32,
    height: u32,
    row_stride: u32,
    has_alpha: bool,
) {
    let bytes_per_src_pixel: usize = if has_alpha { 4 } else { 3 };

    for y in 0..height {
        let flipped_y = height - 1 - y;
        let row_start = data_offset + (y as usize * row_stride as usize);

        for x in 0..width {
            let src_idx = row_start + (x as usize * bytes_per_src_pixel);
            let dst_idx = (flipped_y as usize * width as usize + x as usize) * 4;

            let src_end = src_idx + bytes_per_src_pixel;
            let dst_end = dst_idx + 4;

            if src_end <= src.len() && dst_end <= dst.len() {
                // BMP stores pixels in BGR(A) order; Slint expects RGBA.
                dst[dst_idx]     = src[src_idx + 2]; // R
                dst[dst_idx + 1] = src[src_idx + 1]; // G
                dst[dst_idx + 2] = src[src_idx];     // B
                dst[dst_idx + 3] = if has_alpha { src[src_idx + 3] } else { 255 };
            }
        }
    }
}
