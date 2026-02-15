//! # Slint Platform Implementation for UEFI
//!
//! Bridges the Slint UI framework with the UEFI Graphics Output Protocol.

use alloc::rc::Rc;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, LineBufferProvider};
use slint::platform::{Platform, WindowAdapter};
use crate::gop::Graphics;
use core::cell::RefCell;

/// Type alias for Slint's standard Rgb8 pixel.
pub type Rgb8Pixel = slint::Rgb8Pixel;

/// Custom platform implementation for the UEFI environment.
///
/// This structure maintains the association between Slint's software window
/// and the UEFI GOP (Graphics Output Protocol).
pub struct UefiPlatform {
    /// Slint window adapter for software rendering.
    window: Rc<MinimalSoftwareWindow>,
    /// RefCell to allow interior mutability of the graphics state during the render loop.
    graphics: RefCell<Graphics>,
}

impl UefiPlatform {
    /// Creates a new UEFI platform with initialized graphics.
    ///
    /// # Arguments
    /// * `graphics`: The initialized UEFI Graphics object.
    pub fn new(graphics: Graphics) -> Self {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        Self {
            window,
            graphics: RefCell::new(graphics),
        }
    }
}

impl Platform for UefiPlatform {
    /// Registers the window adapter for Slint's windowing system.
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    /// Provides the current duration since the bootloader started.
    /// Used by Slint for animations and timing.
    fn duration_since_start(&self) -> core::time::Duration {
        // TODO: Implement high-resolution timer using UEFI Timer Protocol.
        core::time::Duration::from_secs(0)
    }
}

/// Specialized renderer that drives Slint output to the GOP hardware frame-buffer.
///
/// Should be called periodically within the main bootloader loop.
pub fn render(platform: &UefiPlatform) {
    let mut graphics = platform.graphics.borrow_mut();
    let (width, height) = graphics.resolution();
    
    // Ensure the Slint window dimensions match the current hardware resolution
    platform.window.set_size(slint::PhysicalSize::new(width as u32, height as u32));

    // Execute drawing commands only if Slint detects a need for repainting
    platform.window.draw_if_needed(|renderer| {
        let fb = graphics.frame_buffer();
        
        // Render line by line to adapt Slint's RGB output to UEFI's BGR format
        renderer.render_by_line(UefiLineRenderer {
            fb,
            width,
            height,
        });
    });
}

/// Internal helper that implements the `LineBufferProvider` trait for Slint.
/// Performs at-render conversion from RGB to UEFI-compatible BGR.
struct UefiLineRenderer<'a> {
    /// Mutable reference to the hardware frame-buffer.
    fb: &'a mut [u8],
    /// Current screen width.
    width: usize,
    /// Current screen height.
    #[allow(dead_code)]
    height: usize,
}

impl<'a> LineBufferProvider for UefiLineRenderer<'a> {
    type TargetPixel = Rgb8Pixel;

    /// Process a single horizontal line of the UI.
    /// 
    /// Converts Slint's Rgb8 pixels into UEFI's BGR 4-byte pixels.
    fn process_line(&mut self, line: usize, range: core::ops::Range<usize>, render_fn: impl FnOnce(&mut [Self::TargetPixel])) {
        // Allocate a temporary buffer for the Slint line rendering
        let mut line_buffer = alloc::vec![Rgb8Pixel::default(); range.len()];
        
        // Populate the line buffer via Slint's internal renderer
        render_fn(&mut line_buffer);
        
        // Flush the line to the hardware frame-buffer with color-channel remapping
        let bytes_per_pixel = 4; // UEFI standard BGRA/BGR8
        let line_offset = line * self.width * bytes_per_pixel;
        
        for (i, pixel) in line_buffer.iter().enumerate() {
            let pixel_index = line_offset + (range.start + i) * bytes_per_pixel;
            if pixel_index + 2 < self.fb.len() {
                // Remap R -> B, G -> G, B -> R for UEFI native format
                self.fb[pixel_index] = pixel.b;
                self.fb[pixel_index + 1] = pixel.g;
                self.fb[pixel_index + 2] = pixel.r;
                // pixel_index + 3 is Reserved/Alpha, which we leave as is
            }
        }
    }
}
