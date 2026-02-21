//! # Configuration Module
//!
//! Loads and deserializes the MBL runtime configuration from the ESP.

use alloc::{string::String, vec::Vec};
use serde::Deserialize;
use uefi::prelude::*;

/// Default timeout in seconds when not specified in the configuration file.
const DEFAULT_TIMEOUT_SECONDS: u32 = 10;

/// Standard path for the MBL configuration file on the ESP.
pub const CONFIG_PATH: &str = "EFI\\MBL\\config.json";

// ---------------------------------------------------------------------------
// Data structures
// ---------------------------------------------------------------------------

/// Top-level runtime configuration.
#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    /// Seconds to wait before auto-booting.
    #[serde(default = "default_timeout")]
    pub timeout: u32,

    /// Manually defined boot entries.
    #[serde(default)]
    pub custom_entries: Vec<ConfigEntry>,
}

/// A single manually-defined boot entry.
#[derive(Clone, Debug, Deserialize)]
pub struct ConfigEntry {
    /// Human-readable label displayed in the menu.
    pub name: String,
    /// Absolute or relative path to the EFI binary.
    pub path: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_TIMEOUT_SECONDS,
            custom_entries: Vec::new(),
        }
    }
}

/// Serde default function for the `timeout` field.
fn default_timeout() -> u32 {
    DEFAULT_TIMEOUT_SECONDS
}

// ---------------------------------------------------------------------------
// Loading
// ---------------------------------------------------------------------------

/// Attempts to load the MBL configuration from `CONFIG_PATH` on the ESP.
///
/// Returns `Config::default()` if the file is missing or contains invalid JSON.
pub fn load_config() -> Config {
    match crate::util::read_file_to_string(CONFIG_PATH) {
        Ok(content) => match serde_json::from_str::<Config>(&content) {
            Ok(config) => config,
            Err(e) => {
                uefi::println!("MBL ERR: JSON parse failed for config.json: {:?}", e);
                Config::default()
            }
        },
        Err(status) => {
            if status.status() != Status::NOT_FOUND {
                uefi::println!("MBL ERR: IO error reading config: {:?}", status);
            }
            Config::default()
        }
    }
}
