//! # Slint Platform Implementation for UEFI
//!
//! Bridges the Slint UI framework with the UEFI Graphics Output Protocol
//! (GOP). Handles window lifecycle, timing, and scanline-based rendering
//! to the raw frame-buffer.

use alloc::{rc::Rc, vec::Vec};
use core::cell::RefCell;
use slint::platform::software_renderer::{
    LineBufferProvider, MinimalSoftwareWindow, RepaintBufferType,
};
use slint::platform::{Platform, WindowAdapter};

use crate::gop::Graphics;

/// Bytes per pixel in the UEFI GOP frame-buffer (BGRA / BGRX).
const FB_BYTES_PER_PIXEL: usize = 4;

// ---------------------------------------------------------------------------
// Platform core
// ---------------------------------------------------------------------------

/// Custom Slint platform backend tailored for the UEFI environment.
pub struct UefiPlatform {
    window: Rc<MinimalSoftwareWindow>,
    graphics: RefCell<Option<Graphics>>,
    elapsed_time: RefCell<core::time::Duration>,
    scanline_buffer: RefCell<Vec<slint::Rgb8Pixel>>,
    scale_factor: f32,
}

impl UefiPlatform {
    /// Creates a new platform instance and computes the DPI scale factor
    /// based on the horizontal resolution.
    ///
    /// | Resolution | Scale |
    /// |------------|-------|
    /// | >= 3840    | 2.0x  |
    /// | >= 2560    | 1.5x  |
    /// | < 2560     | 1.0x  |
    pub fn new(graphics: Graphics) -> Self {
        let (width, _) = graphics.resolution();

        let scale_factor = if width >= 3840 {
            2.0
        } else if width >= 2560 {
            1.5
        } else {
            1.0
        };

        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        window.set_size(slint::PhysicalSize::new(0, 0));

        Self {
            window,
            graphics: RefCell::new(Some(graphics)),
            elapsed_time: RefCell::new(core::time::Duration::from_secs(0)),
            scanline_buffer: RefCell::new(Vec::with_capacity(width)),
            scale_factor,
        }
    }

    /// Releases the exclusive graphics handle.
    ///
    /// Must be called before chainloading to avoid GOP protocol contention.
    pub fn release_graphics(&self) {
        *self.graphics.borrow_mut() = None;
    }

    /// Advances the internal clock by `delta`.
    pub fn tick(&self, delta: core::time::Duration) {
        *self.elapsed_time.borrow_mut() += delta;
    }
}

impl Platform for UefiPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> core::time::Duration {
        *self.elapsed_time.borrow()
    }

    fn set_clipboard_text(&self, _text: &str, _clipboard: slint::platform::Clipboard) {}

    fn clipboard_text(
        &self,
        _clipboard: slint::platform::Clipboard,
    ) -> Option<alloc::string::String> {
        None
    }
}

// ---------------------------------------------------------------------------
// Platform wrapper (required by Slint's `set_platform` API)
// ---------------------------------------------------------------------------

/// Thin wrapper that delegates all `Platform` trait methods to the inner
/// `UefiPlatform` behind an `Rc`.
pub struct CustomPlatformWrapper(pub Rc<UefiPlatform>);

impl Platform for CustomPlatformWrapper {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        self.0.create_window_adapter()
    }

    fn duration_since_start(&self) -> core::time::Duration {
        self.0.duration_since_start()
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

/// Orchestrates the rendering of the Slint UI onto the UEFI GOP frame-buffer.
///
/// Synchronizes the window size and scale factor with the current GOP mode,
/// then draws any dirty regions via the scanline renderer.
pub fn render(platform: &UefiPlatform) {
    let mut graphics_opt = platform.graphics.borrow_mut();
    let graphics = match graphics_opt.as_mut() {
        Some(g) => g,
        None => return,
    };

    let (width, height) = graphics.resolution();
    let physical_size = slint::PhysicalSize::new(width as u32, height as u32);

    // Sync window scaling and dimensions
    if platform.window.size() != physical_size {
        platform
            .window
            .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
                scale_factor: platform.scale_factor,
            });
        platform.window.set_size(physical_size);
    }

    let stride = graphics.stride();
    let fb = graphics.frame_buffer();
    let mut scanline_buffer = platform.scanline_buffer.borrow_mut();

    platform.window.draw_if_needed(|renderer| {
        renderer.render_by_line(FrameBufferLineWriter {
            fb,
            stride,
            buffer: &mut scanline_buffer,
        });
    });
}

/// Implements `LineBufferProvider` for direct GOP framebuffer writes.
///
/// Each call to `process_line` renders a single scanline into a temporary
/// RGB buffer, then copies the pixels into the BGRA framebuffer.
struct FrameBufferLineWriter<'a> {
    fb: &'a mut [u8],
    stride: usize,
    buffer: &'a mut Vec<slint::Rgb8Pixel>,
}

impl<'a> LineBufferProvider for FrameBufferLineWriter<'a> {
    type TargetPixel = slint::Rgb8Pixel;

    fn process_line(
        &mut self,
        line: usize,
        range: core::ops::Range<usize>,
        render_fn: impl FnOnce(&mut [Self::TargetPixel]),
    ) {
        if self.buffer.len() < range.len() {
            self.buffer.resize_with(range.len(), Default::default);
        }

        let sub_buffer = &mut self.buffer[0..range.len()];
        render_fn(sub_buffer);

        let line_offset = line * self.stride * FB_BYTES_PER_PIXEL;
        let start_offset = line_offset + range.start * FB_BYTES_PER_PIXEL;
        let fb_line = &mut self.fb[start_offset..];

        for (i, pixel) in sub_buffer.iter().enumerate() {
            let base = i * FB_BYTES_PER_PIXEL;
            if base + 3 < fb_line.len() {
                // UEFI GOP pixel order: Blue, Green, Red, Reserved
                fb_line[base]     = pixel.b;
                fb_line[base + 1] = pixel.g;
                fb_line[base + 2] = pixel.r;
                fb_line[base + 3] = 255;
            }
        }
    }
}
