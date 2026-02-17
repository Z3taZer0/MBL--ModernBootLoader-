//! # Slint Platform Implementation for UEFI
//!
//! Bridges the Slint UI framework with the UEFI Graphics Output Protocol (GOP).
//! Handles window lifecycle, timing, and rendering to the raw frame-buffer.

use alloc::{rc::Rc, vec::Vec};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, LineBufferProvider};
use slint::platform::{Platform, WindowAdapter};
use crate::gop::Graphics;
use core::cell::RefCell;

/// Standard RGB pixel format used by Slint.
pub type Rgb8Pixel = slint::Rgb8Pixel;

/// Custom platform implementation tailored for the UEFI environment.
pub struct UefiPlatform {
    window: Rc<MinimalSoftwareWindow>,
    graphics: RefCell<Option<Graphics>>,
    start_time: RefCell<core::time::Duration>,
    scanline_buffer: RefCell<Vec<Rgb8Pixel>>,
    scale_factor: f32,
}

impl UefiPlatform {
    pub fn new(graphics: Graphics) -> Self {
        let (width, _) = graphics.resolution();
        
        // Calculate Scale Factor
        // 1080p -> 1.0x
        // 1440p -> 1.5x
        // 4K    -> 2.0x
        let scale_factor = if width >= 3840 {
            2.0
        } else if width >= 2560 {
            1.5
        } else {
            1.0
        };

        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        window.set_size(slint::PhysicalSize::new(0, 0)); // Initial
        
        Self {
            window,
            graphics: RefCell::new(Some(graphics)),
            start_time: RefCell::new(core::time::Duration::from_secs(0)),
            scanline_buffer: RefCell::new(Vec::with_capacity(width)),
            scale_factor,
        }
    }

    pub fn release_graphics(&self) {
        *self.graphics.borrow_mut() = None;
    }

    pub fn tick(&self, delta: core::time::Duration) {
        let mut time = self.start_time.borrow_mut();
        *time += delta;
    }
}

impl Platform for UefiPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> core::time::Duration {
        *self.start_time.borrow()
    }
    
    fn set_clipboard_text(&self, _text: &str, _clipboard: slint::platform::Clipboard) {}
    fn clipboard_text(&self, _clipboard: slint::platform::Clipboard) -> Option<alloc::string::String> { None }
}

/// A wrapper used to satisfy Slint's trait requirements.
pub struct CustomPlatformWrapper(pub Rc<UefiPlatform>);

impl Platform for CustomPlatformWrapper {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        self.0.create_window_adapter()
    }
    fn duration_since_start(&self) -> core::time::Duration {
        self.0.duration_since_start()
    }
}

/// Orchestrates the rendering of the Slint UI onto the UEFI GOP frame-buffer.
pub fn render(platform: &UefiPlatform) {
    let mut graphics_opt = platform.graphics.borrow_mut();
    let graphics = match graphics_opt.as_mut() {
        Some(g) => g,
        None => return,
    };

    let (width, height) = graphics.resolution();
    let physical_size = slint::PhysicalSize::new(width as u32, height as u32);
    
    // Sync window scaling and size
    if platform.window.size() != physical_size {
        platform.window.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
            scale_factor: platform.scale_factor,
        });
        platform.window.set_size(physical_size);
    }

    let stride = graphics.stride();
    let fb = graphics.frame_buffer();
    let mut scanline_buffer = platform.scanline_buffer.borrow_mut();

    platform.window.draw_if_needed(|renderer| {
        renderer.render_by_line(UefiLineRenderer {
            fb,
            stride,
            buffer: &mut scanline_buffer, 
        });
    });
}

/// Implements `LineBufferProvider` for direct framebuffer mapping.
struct UefiLineRenderer<'a> {
    fb: &'a mut [u8],
    stride: usize,
    buffer: &'a mut Vec<Rgb8Pixel>,
}

impl<'a> LineBufferProvider for UefiLineRenderer<'a> {
    type TargetPixel = Rgb8Pixel;

    fn process_line(&mut self, line: usize, range: core::ops::Range<usize>, render_fn: impl FnOnce(&mut [Self::TargetPixel])) {
        if self.buffer.len() < range.len() {
            self.buffer.resize_with(range.len(), Default::default);
        }
        
        let sub_buffer = &mut self.buffer[0..range.len()];
        render_fn(sub_buffer);
        
        const BYTES_PER_PIXEL: usize = 4;
        let line_offset = line * self.stride * BYTES_PER_PIXEL;
        let start_offset = line_offset + range.start * BYTES_PER_PIXEL;
        
        let fb_line_part = &mut self.fb[start_offset..];
        for (i, pixel) in sub_buffer.iter().enumerate() {
            let base = i * BYTES_PER_PIXEL;
            if base + 3 < fb_line_part.len() {
                // UEFI typical order is BGR
                fb_line_part[base] = pixel.b;
                fb_line_part[base + 1] = pixel.g;
                fb_line_part[base + 2] = pixel.r;
                fb_line_part[base + 3] = 255;
            }
        }
    }
}
