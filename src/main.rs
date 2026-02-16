//! # Modern Boot Loader (MBL)
//! Phase 2: Refined UI & Animations.
//!
//! Main entry point orchestrating UEFI boot services, graphics, and the UI loop.

#![no_main]
#![no_std]

extern crate alloc;

// --- Modules ---
mod gop;
mod input;
mod platform;
mod ui;

// --- Imports ---
use alloc::{boxed::Box, rc::Rc};
use slint::{platform::WindowAdapter, ComponentHandle};
use uefi::prelude::*;
use uefi::proto::console::text::Input;

use crate::gop::Graphics;
use crate::platform::{CustomPlatformWrapper, UefiPlatform, render};
use crate::ui::MainWindow; // Slint UI defined in ui.rs

/// Panic Handler: Prints panic info to serial/console then hangs.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    uefi::println!("MBL KERNEL PANIC: {}", info);
    loop {}
}

/// Main Entry Point
#[entry]
fn main() -> Status {
    // 0. Initialize System Table & Helpers
    uefi::helpers::init().expect("Failed to initialize UEFI helpers");
    
    uefi::println!("MBL: Initializing graphics drivers...");

    // 1. Initialize Graphics (GOP)
    let graphics = Graphics::init();
    let (w, h) = graphics.resolution();
    uefi::println!("MBL: Resolution set to {}x{}", w, h);
    
    // 2. Initialize Slint Platform
    uefi::println!("MBL: Setting up UI platform...");
    let platform = Rc::new(UefiPlatform::new(graphics));
    
    // Use the CustomPlatformWrapper to interface with Slint
    slint::platform::set_platform(Box::new(CustomPlatformWrapper(platform.clone())))
        .expect("Failed to set Slint platform");
    
    // 3. Instantiate UI
    uefi::println!("MBL: Creating boot menu interface...");
    let ui = MainWindow::new().expect("Failed to create Slint window");
    ui.show().expect("Failed to show Slint window");
    
    // 4. Initialize Stdin Protocol (Keyboard)
    let stdin_handle = uefi::boot::get_handle_for_protocol::<Input>()
        .expect("Failed to locate Input protocol (stdin)");
    let mut stdin = uefi::boot::open_protocol_exclusive::<Input>(stdin_handle)
        .expect("Failed to open Input protocol");

    // 5. Main Event Loop
    uefi::println!("MBL: Starting render loop (60 FPS)...");
    let delta = core::time::Duration::from_millis(16); // ~60 FPS target
    
    loop {
        // A. Tick Layout/Animations
        platform.tick(delta);
        
        // B. Handle Input (Non-blocking)
        if let Ok(Some(key)) = stdin.read_key() {
            crate::input::handle_key_event(&ui, key);
        }
        
        // C. Render UI to Framebuffer
        render(&platform);
        
        // D. Sync (Sleep)
        uefi::boot::stall(delta);
    }
}
