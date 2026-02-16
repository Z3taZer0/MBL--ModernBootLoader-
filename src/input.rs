//! # Input Handling Module
//!
//! Bridges UEFI standard input events with the Slint UI event system.
//! This allows users to navigate the boot menu using a physical keyboard.

use uefi::proto::console::text::{Key, ScanCode};
use crate::ui::MainWindow;
use slint::{platform::WindowEvent, ComponentHandle, SharedString};

/// Dispatches a UEFI keyboard event to the active Slint window.
/// 
/// This function translates EFI scan codes (like Up/Down arrows) and 
/// printable character codes into Slint `WindowEvent`s.
pub fn handle_key_event(ui: &MainWindow, key: Key) {
    // Determine the logical key name for Slint
    let key_text: Option<SharedString> = match key {
        Key::Special(ScanCode::UP) => Some(SharedString::from("UpArrow")),
        Key::Special(ScanCode::DOWN) => Some(SharedString::from("DownArrow")),
        Key::Special(ScanCode::ESCAPE) => Some(SharedString::from("Escape")),
        
        // Handle Return (Carriage Return / Code 13)
        Key::Printable(c) if u16::from(c) == 13 => Some(SharedString::from("Return")),
        
        // Handle standard printable characters
        Key::Printable(c) => {
            let u = u16::from(c);
            core::char::from_u32(u as u32).map(|ch| {
                let mut buf = [0u8; 4];
                SharedString::from(ch.encode_utf8(&mut buf) as &str)
            })
        }
        _ => None,
    };

    // If we have a valid mapping, dispatch the press and release events
    if let Some(text) = key_text {
        let pressed_event = WindowEvent::KeyPressed { text: text.clone() };
        let released_event = WindowEvent::KeyReleased { text: text };
        
        let _ = ui.window().dispatch_event(pressed_event);
        let _ = ui.window().dispatch_event(released_event);
    }
}
