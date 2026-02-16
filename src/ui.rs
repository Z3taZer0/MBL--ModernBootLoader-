//! # User Interface (Slint) Module
//!
//! Exposes the generated Slint UI components.
//! This module acts as the integration point for the `.slint` file.

slint::include_modules!();

// Map Rust struct to Slint struct
impl From<crate::boot::BootEntry> for BootOption {
    fn from(entry: crate::boot::BootEntry) -> Self {
        let name_lower = entry.name.to_lowercase();
        let icon = if name_lower.contains("windows") {
            "❖" // Standard Windows-like symbol
        } else if name_lower.contains("linux") || name_lower.contains("garuda") {
            "🐧" // Linux penguin
        } else if name_lower.contains("reboot") || name_lower.contains("restart") {
            "↻" // Refresh/Reboot
        } else if name_lower.contains("setup") || name_lower.contains("bios") {
            "⚙" // Gear for settings
        } else {
            "◈" // Generic diamond
        };

        BootOption {
            name: entry.name.into(),
            path: entry.path.into(),
            icon: icon.into(),
        }
    }
}
