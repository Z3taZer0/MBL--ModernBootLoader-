//! # User Interface (Slint) Module
//!
//! Exposes the generated Slint UI components.
//! This module acts as the integration point for the `.slint` file.

slint::include_modules!();

use crate::icons::{get_icon, IconType};

// Maps the internal boot entry to the UI representation with graphical icons.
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
