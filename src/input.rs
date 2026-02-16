//! # Input Handling Module
//!
//! Maps UEFI input events to Slint window events.

use uefi::proto::console::text::{Key, ScanCode};
use crate::ui::MainWindow; // Assuming we move UI to a module
use slint::{platform::WindowEvent, ComponentHandle};

/// Processes a single UEFI key press and dispatches it to the Slint UI.
pub fn handle_key_event(ui: &MainWindow, key: Key) {
    let slint_key: Option<slint::platform::Key> = match key {
        Key::Special(ScanCode::UP) => Some(slint::platform::Key::UpArrow),
        Key::Special(ScanCode::DOWN) => Some(slint::platform::Key::DownArrow),
        Key::Printable(c) if u16::from(c) == '\r' as u16 => Some(slint::platform::Key::Return),
        // Add more keys as needed
        _ => None,
    };

    if let Some(k) = slint_key {
        let text: slint::SharedString = k.into();
        let pressed = WindowEvent::KeyPressed { text: text.clone() };
        let released = WindowEvent::KeyReleased { text };
        
        let _ = ui.window().dispatch_event(pressed);
        // Dispatch release immediately after press for simple "click" behavior
        let _ = ui.window().dispatch_event(released);
    }
}
