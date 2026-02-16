use alloc::{string::String, vec::Vec};
use serde::Deserialize;
use uefi::{
    prelude::*,
    proto::media::file::{File, FileAttribute, FileMode},
    proto::media::fs::SimpleFileSystem,
    CStr16,
};
use crate::boot::{BootEntry, BootManager};

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_timeout")]
    pub timeout: u64,
    #[serde(default)]
    pub default_entry: Option<String>,
    #[serde(default)]
    pub custom_entries: Vec<ConfigEntry>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConfigEntry {
    pub name: String,
    pub path: String,
}

fn default_timeout() -> u64 {
    5
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: 5,
            default_entry: None,
            custom_entries: Vec::new(),
        }
    }
}

pub fn load_config() -> Config {
    let path = "EFI\\MBL\\config.json";
    uefi::println!("MBL: Attempting to load config from {}", path);

    match read_file_to_string(path) {
        Ok(content) => {
            uefi::println!("MBL: Config file read, length: {} chars", content.len());
            // Debug print first 50 chars
            let debug_snipped = if content.len() > 50 { &content[0..50] } else { &content };
            uefi::println!("MBL: Content start: {}", debug_snipped);

            match serde_json::from_str::<Config>(&content) {
                Ok(config) => {
                    uefi::println!("MBL: JSON parsed successfully.");
                    config
                },
                Err(e) => {
                    uefi::println!("MBL: JSON parse error: {:?}", e);
                    Config::default()
                }
            }
        },
        Err(status) => {
            uefi::println!("MBL: Failed to read config file: {:?}", status);
            Config::default()
        }
    }
}

fn read_file_to_string(path: &str) -> uefi::Result<String> {
    // We must handle the case where file might not exist gracefully, returning Err(Status::NOT_FOUND)
    
    // 1. Get FS Handle
    let handle = uefi::boot::get_handle_for_protocol::<SimpleFileSystem>()?;
    let mut fs = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle)?;
    let mut root = fs.open_volume()?;

    // 2. Open File
    let mut path_buf = [0u16; 256];
    let filename = CStr16::from_str_with_buf(path, &mut path_buf).map_err(|_| Status::INVALID_PARAMETER)?;

    // Use Open logic similar to check_file but for reading
    let file = root.open(filename, FileMode::Read, FileAttribute::empty());
    
    if let Err(e) = file {
        return Err(uefi::Error::from(e.status()));
    }

    let mut file_handle = file.unwrap().into_regular_file().ok_or(Status::NOT_FOUND)?;

    // 3. Get Size
    let mut info_buf = [0u8; 1024];
    let info = file_handle.get_info::<uefi::proto::media::file::FileInfo>(&mut info_buf)
        .map_err(|_| Status::ABORTED)?;
    let size = info.file_size() as usize;

    // 4. Read
    let mut buffer = alloc::vec![0u8; size];
    file_handle.read(&mut buffer).map_err(|_| Status::ABORTED)?;

    // 5. Convert
    Ok(String::from_utf8(buffer).map_err(|_| Status::INVALID_PARAMETER)?)
}
