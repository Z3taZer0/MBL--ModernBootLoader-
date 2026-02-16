//! # User Interface (Slint) Module
//!
//! Exposes the generated Slint UI components.
//! This module acts as the integration point for the `.slint` file.

slint::include_modules!();

// Map Rust struct to Slint struct
impl From<crate::boot::BootEntry> for BootOption {
    fn from(entry: crate::boot::BootEntry) -> Self {
        BootOption {
            name: entry.name.into(),
            path: entry.path.into(),
        }
    }
}
