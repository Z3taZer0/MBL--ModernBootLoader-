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
    let key_name = match key {
        Key::Special(ScanCode::UP) => "UpArrow",
        Key::Special(ScanCode::DOWN) => "DownArrow",
        Key::Special(ScanCode::ESCAPE) => "Escape",
        // Standard code for Enter/Return
        Key::Printable(c) if u16::from(c) == 13 => "Return",
        _ => "",
    };

    if !key_name.is_empty() {
        let text = SharedString::from(key_name);
        let _ = ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        let _ = ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    } else if let Key::Printable(c) = key {
        // Fallback for character input (limited use in bootloader, but good for completeness)
        if let Some(ch) = core::char::from_u32(u16::from(c) as u32) {
            let mut buf = [0u8; 4];
            let s = SharedString::from(ch.encode_utf8(&mut buf) as &str);
            let _ = ui.window().dispatch_event(WindowEvent::KeyPressed { text: s.clone() });
            let _ = ui.window().dispatch_event(WindowEvent::KeyReleased { text: s });
        }
    }
}
