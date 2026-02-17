//! # Modern Boot Loader (MBL)
//! 
//! MBL is a lightweight, responsive, and visually appealing UEFI bootloader
//! written in Rust. It leverages the Slint framework for its GUI and
//! uefi-rs for direct interaction with UEFI boot and runtime services.

#![no_main]
#![no_std]

extern crate alloc;

// --- Modules ---
mod boot;
mod config; 
mod gop;
mod input;
mod platform;
mod ui;
mod util;
mod icons;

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

/// Frame rate targets for the UI loop (~60 FPS).
const UI_TICK_RATE_MS: u64 = 16;

/// Panic Handler: Prints panic info to the console and halts execution.
/// In UEFI environments, this ensures we don't silently crash.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    uefi::println!("\n!!! MBL KERNEL PANIC !!!\nDETAILS: {}\nSYSTEM HALTED.", info);
    loop {}
}

/// Main entry point for the Modern Boot Loader.
#[entry]
fn main() -> Status {
    // 1. Initialize UEFI standard services
    uefi::helpers::init().expect("Failed to initialize UEFI helpers");
    
    uefi::println!("MBL: Initializing hardware interface...");

    // 2. Setup Graphics Output Protocol (GOP)
    let graphics = Graphics::init();
    let (width, height) = graphics.resolution();
    uefi::println!("MBL: Surface resolution: {}x{}", width, height);
    
    // 3. Initialize Slint platform bridge
    let platform = Rc::new(UefiPlatform::new(graphics));
    slint::platform::set_platform(Box::new(CustomPlatformWrapper(platform.clone())))
        .expect("Failed to register Slint platform backend");
    
    // 4. Build and configure the UI
    let ui = MainWindow::new().expect("Failed to instantiate UI components");
    
    let config = load_config();
    uefi::println!("MBL: Runtime config loaded (Timeout: {}s)", config.timeout);

    // 5. Discover bootable entries
    let entries = BootManager::scan(Some(&config));
    
    // 6. Map internal boot entries to UI models
    let ui_options: Vec<BootOption> = entries.iter().map(|e| e.clone().into()).collect();
    let model = alloc::rc::Rc::new(slint::VecModel::from(ui_options));
    ui.set_boot_options(model.into());

    ui.show().expect("Failed to display UI window");
    
    // 7. Initialize non-blocking input protocol
    let stdin_handle = uefi::boot::get_handle_for_protocol::<Input>()
        .expect("Failed to locate standard input protocol");
    let mut stdin = uefi::boot::open_protocol_exclusive::<Input>(stdin_handle)
        .expect("Failed to acquire exclusive input access");

    // 8. Execute Main App Loop
    let delta = core::time::Duration::from_millis(UI_TICK_RATE_MS);
    
    loop {
        // A. Process Boot Selection
        // The UI handles the selection index and state; we monitor it for "loading" signals.
        if ui.get_loading() {
            let selected_idx = ui.get_selected_index() as usize;
            
            if selected_idx < entries.len() {
                let entry = &entries[selected_idx];
                let path = entry.path.clone();
                let disk_handle = entry.handle;

                uefi::println!("MBL: Selection confirmed ({}). Preparing jump...", path);

                // CRITICAL SHUTDOWN SEQUENCE:
                // We MUST release all hardware locks (Graphics, Input, Window) before
                // jumping into the child application to avoid protocol contention.
                platform.release_graphics(); 
                core::mem::drop(stdin);
                core::mem::drop(ui);
                core::mem::drop(platform); 
                
                // Final handover
                let status = BootManager::load_and_start_image(disk_handle, &path);
                
                // If the OS fails to start (e.g. invalid binary), we restart the system to recover.
                uefi::println!("MBL: OS handover failed with status {:?}. Restarting...", status);
                uefi::runtime::reset(uefi::runtime::ResetType::WARM, status, None);
            }
        }

        // B. Update Platform Physics/Animations
        platform.tick(delta);
        
        // C. Poll Input events
        if let Ok(Some(key)) = stdin.read_key() {
            crate::input::handle_key_event(&ui, key);
        }
        
        // D. Draw screen frame
        render(&platform);
        
        // E. Sync with CPU stall
        uefi::boot::stall(delta);
    }
}
