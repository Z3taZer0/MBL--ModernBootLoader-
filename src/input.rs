//! # Input Handling Module
//!
//! Bridges UEFI standard input events with the Slint UI event system.
//! This allows users to navigate the boot menu using a physical keyboard.

use slint::{platform::WindowEvent, ComponentHandle, SharedString};
use uefi::proto::console::text::{Key, ScanCode};

use crate::ui::MainWindow;

/// UEFI character code for the Enter / Return key.
const CHAR_CODE_ENTER: u16 = 13;

/// Dispatches a UEFI keyboard event to the active Slint window.
///
/// Translates EFI scan codes (Up, Down, Escape) and the Enter key into
/// the Slint `WindowEvent` key-press / key-release pair that the `.slint`
/// `FocusScope` expects.
pub fn handle_key_event(ui: &MainWindow, key: Key) {
    let key_name = match key {
        Key::Special(ScanCode::UP)     => "UpArrow",
        Key::Special(ScanCode::DOWN)   => "DownArrow",
        Key::Special(ScanCode::ESCAPE) => "Escape",
        Key::Printable(c) if u16::from(c) == CHAR_CODE_ENTER => "Return",
        _ => "",
    };

    if !key_name.is_empty() {
        dispatch_key_pair(ui, SharedString::from(key_name));
    } else if let Key::Printable(c) = key {
        if let Some(ch) = core::char::from_u32(u16::from(c) as u32) {
            let mut buf = [0u8; 4];
            let text = SharedString::from(ch.encode_utf8(&mut buf) as &str);
            dispatch_key_pair(ui, text);
        }
    }
}

/// Sends a matched key-press followed by key-release event to the Slint window.
fn dispatch_key_pair(ui: &MainWindow, text: SharedString) {
    let _ = ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    let _ = ui.window().dispatch_event(WindowEvent::KeyReleased { text });
}
