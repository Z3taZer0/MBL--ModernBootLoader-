//! # Graphics Output Protocol (GOP) Module
//!
//! Handles initialization and management of the UEFI video frame-buffer.

use uefi::proto::console::gop::GraphicsOutput;
use uefi::boot;

/// Represents the graphics state and provide access to the frame-buffer.
pub struct Graphics {
    /// Scoped protocol handle for the GOP.
    gop: boot::ScopedProtocol<GraphicsOutput>,
}

impl Graphics {
    /// Initializes the GOP and sets the highest available resolution.
    ///
    /// # Panics
    /// Panics if the Graphics Output Protocol cannot be located or opened.
    pub fn init() -> Self {
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>()
            .expect("Failed to locate Graphics Output Protocol");
            
        let gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)
            .expect("Failed to open Graphics Output Protocol");
            
        let mut graphics = Self { gop };
        graphics.set_highest_resolution();
        graphics
    }

    /// Iterates through all supported modes and selects the one with the highest pixel count.
    fn set_highest_resolution(&mut self) {
        let mut best_mode = None;
        let mut max_pixels = 0;

        for mode in self.gop.modes() {
            let info = mode.info();
            let (width, height) = info.resolution();
            let pixels = width * height;
            
            if pixels > max_pixels {
                max_pixels = pixels;
                best_mode = Some(mode);
            }
        }

        if let Some(mode) = best_mode {
            self.gop.set_mode(&mode).expect("Failed to set graphics mode");
        }
    }

    /// Provides a mutable slice of the raw frame-buffer.
    ///
    /// # Safety
    /// This function performs a raw pointer cast to create a slice covering the entire frame-buffer memory.
    pub fn frame_buffer(&mut self) -> &mut [u8] {
        let mut fb = self.gop.frame_buffer();
        unsafe {
            core::slice::from_raw_parts_mut(fb.as_mut_ptr(), fb.size())
        }
    }

    /// Returns the current resolution (horizontal pixels, vertical pixels).
    pub fn resolution(&self) -> (usize, usize) {
        self.gop.current_mode_info().resolution()
    }
}
