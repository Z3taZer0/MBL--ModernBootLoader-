//! # Modern Boot Loader (MBL)
//! Phase 4: Polish & Configuration.
//!
//! Main entry point orchestrating UEFI boot services, graphics, and the UI loop.

#![no_main]
#![no_std]

extern crate alloc;

// --- Modules ---
mod boot;
mod config; // New Config Module
mod gop;
mod input;
mod platform;
mod ui;

// --- Imports ---
use alloc::{boxed::Box, rc::Rc, vec::Vec};
use slint::ComponentHandle;
use uefi::prelude::*;
use uefi::proto::console::text::Input;

use crate::boot::BootManager;
use crate::config::load_config;
use crate::gop::Graphics;
use crate::platform::{CustomPlatformWrapper, UefiPlatform, render};
use crate::ui::{MainWindow, BootOption};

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
    
    slint::platform::set_platform(Box::new(CustomPlatformWrapper(platform.clone())))
        .expect("Failed to set Slint platform");
    
    // 3. Instantiate UI
    uefi::println!("MBL: Creating boot menu interface...");
    let ui = MainWindow::new().expect("Failed to create Slint window");
    
    // 3a. Load Config
    uefi::println!("MBL: Loading configuration...");
    let config = load_config();
    uefi::println!("MBL: Config loaded. Timeout: {}s", config.timeout);

    // 3b. Scan for Boot Entries
    uefi::println!("MBL: Scanning for bootloaders...");
    let entries = BootManager::scan(Some(&config));
    
    // 3c. Populate UI Model
    let ui_options: Vec<BootOption> = entries.iter().map(|e| e.clone().into()).collect();
    let model = alloc::rc::Rc::new(slint::VecModel::from(ui_options));
    ui.set_boot_options(model.into());

    // 3d. Handle Boot Selection
    let _ui_handle = ui.as_weak();
    ui.on_boot_selected(move |path| {
        let path_str = path.as_str();
        uefi::println!("MBL: User selected: {}", path_str);
        
        let status = BootManager::load_and_start_image(path_str);
        if status != Status::SUCCESS {
            uefi::println!("MBL: Boot failed: {:?}", status);
        }
    });

    ui.show().expect("Failed to show Slint window");
    
    // 4. Initialize Stdin Protocol (Keyboard)
    let stdin_handle = uefi::boot::get_handle_for_protocol::<Input>()
        .expect("Failed to locate Input protocol (stdin)");
    let mut stdin = uefi::boot::open_protocol_exclusive::<Input>(stdin_handle)
        .expect("Failed to open Input protocol");

    // 5. Main Event Loop
    uefi::println!("MBL: Starting render loop (60 FPS)...");
    let delta = core::time::Duration::from_millis(16); // ~60 FPS target
    
    // Optional: Implement Auto-boot timeout logic here if desired
    // For now, we respect the config loading but stick to manual selection
    // to strictly follow the "Personalize" request which usually implies *visual* or *content* changes first.
    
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
