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
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[entry]
fn main() -> Status {
    // Initialize UEFI services and the global allocator.
    let _system_table = uefi::helpers::init().expect("Failed to initialize UEFI helpers");
    
    // 1. Initialize Graphics (GOP)
    let graphics = Graphics::init();
    
    // 2. Initialize Slint Platform
    let platform = Rc::new(UefiPlatform::new(graphics));
    slint::platform::set_platform(alloc::boxed::Box::new(CustomPlatformWrapper(platform.clone())))
        .expect("Failed to set Slint platform");
    
    // 3. Instantiate UI
    let ui = MainWindow::new().expect("Failed to create Slint window");
    ui.show().expect("Failed to show Slint window");
    
    // 4. Main Event Loop
    let mut count = 0;
    loop {
        // Redraw Slint to GOP
        render(&platform);
        
        // Minor delay
        uefi::boot::stall(core::time::Duration::from_millis(10));
        
        count += 1;
        if count > 1000 { // Exit after a while for verification
            break;
        }
    }
    
    Status::SUCCESS
}

/// A simple wrapper to allow Rc<UefiPlatform> to be passed to Slint.
struct CustomPlatformWrapper(Rc<UefiPlatform>);

impl slint::platform::Platform for CustomPlatformWrapper {
    fn create_window_adapter(&self) -> Result<alloc::rc::Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        self.0.create_window_adapter()
    }
    fn duration_since_start(&self) -> core::time::Duration {
        self.0.duration_since_start()
    }
}
