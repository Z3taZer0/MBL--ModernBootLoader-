//! # Graphics Output Protocol (GOP) Module
//!
//! Handles initialization and management of the UEFI video frame-buffer.
//! This module abstracts the raw UEFI GOP interface into a safe, high-level API
//! used by the Slint platform backend for rendering.

use uefi::proto::console::gop::GraphicsOutput;
use uefi::boot;

/// Represents the graphics state and provide access to the hardware frame-buffer.
pub struct Graphics {
    /// Scoped protocol handle for the GOP.
    /// Holding thisEnsures that we maintain exclusive access to the display
    /// as long as this struct exists.
    gop: boot::ScopedProtocol<GraphicsOutput>,
}

impl Graphics {
    /// Initializes the GOP and automatically selects the highest available resolution.
    ///
    /// # Panics
    /// Panics if the Graphics Output Protocol cannot be located or opened exclusively.
    pub fn init() -> Self {
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>()
            .expect("Failed to locate Graphics Output Protocol handle");
            
        let gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)
            .expect("Failed to open Graphics Output Protocol in exclusive mode");
            
        let mut graphics = Self { gop };
        graphics.set_highest_resolution();
        graphics
    }

    /// Iterates through all hardware-supported display modes and selects 
    /// the one with the highest total pixel count.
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
            self.gop.set_mode(&mode).expect("Failed to set graphics mode to highest resolution");
        }
    }

    /// Provides a mutable slice of the raw hardware frame-buffer.
    ///
    /// # Safety
    /// This function performs a raw pointer cast to create a slice covering 
    /// the entire VRAM region assigned to the display.
    /// 
    /// It assumes the UEFI firmware provides a valid frame-buffer base address 
    /// and size. The returned slice is tied to the lifetime of `&mut self`.
    pub fn frame_buffer(&mut self) -> &mut [u8] {
        let mut fb = self.gop.frame_buffer();
        // SAFETY: We trust the GOP protocol to provide valid framebuffer address and size.
        // Direct pixel manipulation via sliced memory is standard in no_std graphics.
        unsafe {
            core::slice::from_raw_parts_mut(fb.as_mut_ptr(), fb.size())
        }
    }

    /// Returns the current logical resolution (width, height) in pixels.
    pub fn resolution(&self) -> (usize, usize) {
        self.gop.current_mode_info().resolution()
    }

    /// Returns the current hardware stride (total pixels per scan line).
    /// 
    /// On some hardware, the stride may be larger than the width due to
    /// memory alignment requirements (padding).
    pub fn stride(&self) -> usize {
        self.gop.current_mode_info().stride()
    }
}
