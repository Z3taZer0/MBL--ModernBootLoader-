//! # Modern Boot Loader (MBL)
//! Phase 2: Graphics and Slint Integration.

#![no_main]
#![no_std]

extern crate alloc;

mod gop;
mod platform;

use uefi::prelude::*;
use crate::gop::Graphics;
use crate::platform::{UefiPlatform, render};
use alloc::rc::Rc;

// Pull in the generated Slint UI
slint::include_modules!();

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    uefi::println!("MBL KERNEL PANIC: {}", info);
    loop {}
}

#[entry]
fn main() -> Status {
    // Initialize UEFI services and the global allocator.
    uefi::helpers::init().expect("Failed to initialize UEFI helpers");
    
    uefi::println!("MBL Phase 2: Graphics Initialization...");
    
    // 1. Initialize Graphics (GOP)
    let graphics = Graphics::init();
    let (w, h) = graphics.resolution();
    uefi::println!("GOP Initialized: {}x{}", w, h);
    
    // 2. Initialize Slint Platform
    let platform = Rc::new(UefiPlatform::new(graphics));
    slint::platform::set_platform(alloc::boxed::Box::new(CustomPlatformWrapper(platform.clone())))
        .expect("Failed to set Slint platform");
    
    // 3. Instantiate UI
    uefi::println!("Initializing Slint Application...");
    let ui = MainWindow::new().expect("Failed to create Slint window");
    ui.show().expect("Failed to show Slint window");
    
    // 4. Main Event Loop
    uefi::println!("Entering Main Render Loop...");
    let mut count = 0;
    loop {
        // Redraw Slint to GOP
        render(&platform);
        
        // Minor delay
        uefi::boot::stall(core::time::Duration::from_millis(10));
        
        count += 1;
        if count > 500 { // Exit after ~5 seconds
            uefi::println!("MBL Phase 2 verification complete.");
            break;
        }
    }
    
    Status::SUCCESS
}

struct CustomPlatformWrapper(Rc<UefiPlatform>);

impl slint::platform::Platform for CustomPlatformWrapper {
    fn create_window_adapter(&self) -> Result<alloc::rc::Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        self.0.create_window_adapter()
    }
    fn duration_since_start(&self) -> core::time::Duration {
        self.0.duration_since_start()
    }
}
