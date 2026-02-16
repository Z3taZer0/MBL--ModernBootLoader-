//! # Configuration Module
//! 
//! Handles the loading and parsing of the `config.json` file.
//! Uses `serde` for JSON deserialization in a no_std environment.

use alloc::{string::String, vec::Vec};
use serde::Deserialize;
use uefi::prelude::*;

/// Represents the global configuration for the Modern Boot Loader.
#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    /// Number of seconds to wait before auto-booting or displaying the menu.
    #[serde(default = "default_timeout")]
    pub timeout: u32,
    /// Manually defined boot entries for systems that aren't auto-detected.
    #[serde(default)]
    pub custom_entries: Vec<ConfigEntry>,
}

/// A specific boot entry defined in the configuration file.
#[derive(Clone, Debug, Deserialize)]
pub struct ConfigEntry {
    /// Human-readable label for the menu.
    pub name: String,
    /// Absolute or relative path to the EFI binary.
    pub path: String,
}

/// Fallback timeout value if not specified in JSON.
fn default_timeout() -> u32 {
    5
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: 5,
            custom_entries: Vec::new(),
        }
    }
}

/// Standard internal path for the MBL configuration file.
pub const CONFIG_PATH: &str = "EFI\\MBL\\config.json";

/// Attempts to load the MBL configuration from the ESP.
/// 
/// If the file is missing or corrupt, it returns the `Default` configuration.
pub fn load_config() -> Config {
    match crate::util::read_file_to_string(CONFIG_PATH) {
        Ok(content) => {
            match serde_json::from_str::<Config>(&content) {
                Ok(config) => config,
                Err(e) => {
                    uefi::println!("MBL ERR: JSON mapping failed for config.json: {:?}", e);
                    Config::default()
                }
            }
        },
        Err(status) => {
            if status.status() != Status::NOT_FOUND {
                uefi::println!("MBL ERR: Hardware IO error reading config: {:?}", status);
            }
            Config::default()
        }
    }
}
