//! # User Interface (Slint) Module
//!
//! Re-exports the Slint-generated UI components and provides the mapping
//! from internal `BootEntry` data to the Slint `BootOption` model.

slint::include_modules!();

use crate::icons::{get_icon, IconType};

/// Converts a `BootEntry` into a Slint `BootOption` with the appropriate
/// graphical icon based on the entry name.
impl From<crate::boot::BootEntry> for BootOption {
    fn from(entry: crate::boot::BootEntry) -> Self {
        let name_lower = entry.name.to_lowercase();

        let icon_type = if name_lower.contains("windows") {
            IconType::Windows
        } else if name_lower.contains("garuda") {
            IconType::Garuda
        } else if name_lower.contains("linux") {
            IconType::Linux
        } else if name_lower.contains("reboot") || name_lower.contains("restart") {
            IconType::Reboot
        } else {
            IconType::Fallback
        };

        BootOption {
            name: entry.name.into(),
            path: entry.path.into(),
            icon: get_icon(icon_type),
        }
    }
}
