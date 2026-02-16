//! # Slint Platform Implementation for UEFI
//!
//! Bridges the Slint UI framework with the UEFI Graphics Output Protocol.

use alloc::{rc::Rc, boxed::Box, vec::Vec};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, LineBufferProvider};
use slint::platform::{Platform, WindowAdapter};
use crate::gop::Graphics;
use core::cell::RefCell;

/// Type alias for Slint's standard Rgb8 pixel.
pub type Rgb8Pixel = slint::Rgb8Pixel;

/// Custom platform implementation for the UEFI environment.
pub struct UefiPlatform {
    window: Rc<MinimalSoftwareWindow>,
    graphics: RefCell<Graphics>,
    start_time: RefCell<core::time::Duration>,
}

impl UefiPlatform {
    /// Creates a new UEFI platform with initialized graphics.
    pub fn new(graphics: Graphics) -> Self {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        Self {
            window,
            graphics: RefCell::new(graphics),
            start_time: RefCell::new(core::time::Duration::from_secs(0)),
        }
    }

    /// Increments the internal timer.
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
}

/// Helper struct to wrap `UefiPlatform` for Slint's `set_platform`.
pub struct CustomPlatformWrapper(pub Rc<UefiPlatform>);

impl Platform for CustomPlatformWrapper {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        self.0.create_window_adapter()
    }
    fn duration_since_start(&self) -> core::time::Duration {
        self.0.duration_since_start()
    }
}

/// Helper to render Slint to the GOP frame-buffer.
pub fn render(platform: &UefiPlatform) {
    let mut graphics = platform.graphics.borrow_mut();
    let (width, height) = graphics.resolution();
    
    platform.window.set_size(slint::PhysicalSize::new(width as u32, height as u32));

    platform.window.draw_if_needed(|renderer| {
        let fb = graphics.frame_buffer();
        renderer.render_by_line(UefiLineRenderer {
            fb,
            width,
            buffer: Vec::with_capacity(width), // Pre-allocate capacity
        });
    });
}

/// Internal helper for line-by-line rendering.
struct UefiLineRenderer<'a> {
    fb: &'a mut [u8],
    width: usize,
    buffer: Vec<Rgb8Pixel>,
}

impl<'a> LineBufferProvider for UefiLineRenderer<'a> {
    type TargetPixel = Rgb8Pixel;

    fn process_line(&mut self, line: usize, range: core::ops::Range<usize>, render_fn: impl FnOnce(&mut [Self::TargetPixel])) {
        // Resize buffer to fit the requested range
        if self.buffer.len() < range.len() {
            self.buffer.resize_with(range.len(), Default::default);
        }
        
        let sub_buffer = &mut self.buffer[0..range.len()];
        render_fn(sub_buffer);
        
        // Optimize: Use constants for pixel stride
        const BYTES_PER_PIXEL: usize = 4; // UEFI BGRA/BGRR
        
        let line_offset = line * self.width * BYTES_PER_PIXEL;
        let start_offset = line_offset + range.start * BYTES_PER_PIXEL;
        
        // Safety: Bounds check is performed implicitly by slice indexing, but we can verify once.
        let fb_len = self.fb.len();
        
        for (i, pixel) in sub_buffer.iter().enumerate() {
            let pixel_index = start_offset + i * BYTES_PER_PIXEL;
            
            // Check if we are within bounds (should be guaranteed by width/height but GOP can be tricky)
            if pixel_index + 2 < fb_len {
                // Direct BGR mapping
                self.fb[pixel_index] = pixel.b;
                self.fb[pixel_index + 1] = pixel.g;
                self.fb[pixel_index + 2] = pixel.r;
                // Leave Alpha/Reserved byte touched or untouched? 
                // Usually it's better to leave it or set to 0/255 depending on mode, 
                // but usually MBL ignores alpha for now. 
            }
        }
    }
}
