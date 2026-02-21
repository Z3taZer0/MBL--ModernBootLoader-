//! # Modern Boot Loader (MBL)
//!
//! MBL is a lightweight, responsive, and visually refined UEFI bootloader
//! written in Rust. It leverages the Slint framework for its GUI and
//! `uefi-rs` for direct interaction with UEFI boot and runtime services.

#![no_main]
#![no_std]

extern crate alloc;

// --- Modules (alphabetical) ---
mod boot;
mod config;
mod gop;
mod icons;
mod input;
mod platform;
mod ui;
mod util;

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

/// Target frame interval for the UI loop (~60 FPS).
const UI_TICK_RATE_MS: u64 = 16;

/// Panic handler: prints diagnostic info and halts the CPU.
///
/// In UEFI environments this ensures a visible error on the serial console
/// rather than a silent crash.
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

    // 4. Build the UI
    let ui = MainWindow::new().expect("Failed to instantiate UI components");

    let config = load_config();
    uefi::println!("MBL: Runtime config loaded (Timeout: {}s)", config.timeout);

    // 5. Discover bootable entries
    let entries = BootManager::scan(Some(&config));

    // 6. Map boot entries to the Slint model
    let ui_options: Vec<BootOption> = entries.iter().map(|e| e.clone().into()).collect();
    let model = Rc::new(slint::VecModel::from(ui_options));
    ui.set_boot_options(model.into());
    ui.show().expect("Failed to display UI window");

    // 7. Acquire non-blocking keyboard input
    let stdin_handle = uefi::boot::get_handle_for_protocol::<Input>()
        .expect("Failed to locate standard input protocol");
    let mut stdin = uefi::boot::open_protocol_exclusive::<Input>(stdin_handle)
        .expect("Failed to acquire exclusive input access");

    // 8. Main application loop
    let delta = core::time::Duration::from_millis(UI_TICK_RATE_MS);

    loop {
        // A. Check for boot selection
        if ui.get_loading() {
            let selected_idx = ui.get_selected_index() as usize;

            if selected_idx < entries.len() {
                let entry = &entries[selected_idx];
                let path = entry.path.clone();
                let disk_handle = entry.handle;

                uefi::println!("MBL: Selection confirmed ({}). Preparing jump...", path);

                // Release all hardware locks before chainloading to avoid
                // protocol contention with the child image.
                platform.release_graphics();
                core::mem::drop(stdin);
                core::mem::drop(ui);
                core::mem::drop(platform);

                let status = BootManager::load_and_start_image(disk_handle, &path);

                // If the OS fails to start, warm-reset to recover.
                uefi::println!("MBL: OS handover failed ({:?}). Restarting...", status);
                uefi::runtime::reset(uefi::runtime::ResetType::WARM, status, None);
            }
        }

        // B. Advance platform animations / timers
        platform.tick(delta);

        // C. Poll keyboard input
        if let Ok(Some(key)) = stdin.read_key() {
            crate::input::handle_key_event(&ui, key);
        }

        // D. Render frame
        render(&platform);

        // E. CPU stall to control frame rate
        uefi::boot::stall(delta);
    }
}
