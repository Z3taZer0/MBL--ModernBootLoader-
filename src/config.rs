//! # Configuration Module
//! 
//! Handles the loading and parsing of the `config.json` file.
//! Uses `serde` for JSON deserialization in a no_std environment.

use alloc::{string::String, vec::Vec};
use serde::Deserialize;
use uefi::prelude::*;
use uefi::CStr16;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileInfo};
use uefi::proto::media::fs::SimpleFileSystem;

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
    match read_file_to_string(CONFIG_PATH) {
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

/// Internal helper to read a file's raw bytes and convert them to a Rust String.
fn read_file_to_string(path: &str) -> uefi::Result<String> {
    let handle = uefi::boot::get_handle_for_protocol::<SimpleFileSystem>()?;
    let mut fs = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle)?;
    let mut root = fs.open_volume()?;

    let mut path_buf = [0u16; 256];
    let filename = CStr16::from_str_with_buf(path, &mut path_buf)
        .map_err(|_| Status::INVALID_PARAMETER)?;

    let file = root.open(filename, FileMode::Read, FileAttribute::empty())
        .map_err(|e| uefi::Error::from(e.status()))?;

    let mut file_handle = file.into_regular_file().ok_or(Status::NOT_FOUND)?;

    let mut info_buf = [0u8; 1024];
    let info = file_handle.get_info::<FileInfo>(&mut info_buf)
        .map_err(|_| Status::ABORTED)?;
    let size = info.file_size() as usize;

    let mut buffer = alloc::vec![0u8; size];
    file_handle.read(&mut buffer).map_err(|_| Status::ABORTED)?;

    String::from_utf8(buffer).map_err(|_| Status::INVALID_PARAMETER.into())
}
