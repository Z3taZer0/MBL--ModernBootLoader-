use alloc::{string::String, vec::Vec};
use uefi::{
    prelude::*,
    proto::{
        media::file::{Directory, File, FileAttribute, FileInfo},
        media::fs::SimpleFileSystem,
    },
    CStr16,
};

pub const PATH_WINDOWS: &str = "EFI\\Microsoft\\Boot\\bootmgfw.efi";
pub const PATH_LINUX_GRUB: &str = "EFI\\GRUB\\grubx64.efi";
pub const PATH_LINUX_FB: &str = "EFI\\BOOT\\BOOTX64.EFI";
pub const PATH_SHELL: &str = "EFI\\Tools\\Shell.efi";

#[derive(Clone, Debug)]
pub struct BootEntry {
    pub name: String,
    pub path: String,
}

pub struct BootManager;

impl BootManager {
    /// Scans the ESP for known bootloaders.
    pub fn scan(config: Option<&crate::config::Config>) -> Vec<BootEntry> {
        let mut entries = Vec::new();

        // 1. Auto-Scan (Standard)
        if let Ok(handle) = uefi::boot::get_handle_for_protocol::<SimpleFileSystem>() {
            if let Ok(mut fs) = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                if let Ok(mut root) = fs.open_volume() {
                    let known_paths = [
                        ("Windows Boot Manager", PATH_WINDOWS),
                        ("Linux (GRUB)", PATH_LINUX_GRUB),
                        ("Linux (Fallback)", PATH_LINUX_FB),
                        ("Shell/Tool", PATH_SHELL),
                    ];

                    for (name, path) in known_paths {
                        if Self::check_file(&mut root, path) {
                            entries.push(BootEntry {
                                name: String::from(name),
                                path: String::from(path),
                            });
                        }
                    }
                }
            }
        }
        
        // 2. Add Config Entries if available
        if let Some(cfg) = config {
            for entry in &cfg.custom_entries {
                entries.push(BootEntry {
                    name: entry.name.clone(),
                    path: entry.path.clone(),
                });
            }
        }
        
        entries.push(BootEntry {
            name: String::from("Reboot System"),
            path: String::from("sys:reboot"),
        });

        entries
    }

    fn check_file(root: &mut Directory, path: &str) -> bool {
        let mut buf = [0u16; 256];
        if let Ok(filename) = CStr16::from_str_with_buf(path, &mut buf) {
             root.open(filename, uefi::proto::media::file::FileMode::Read, FileAttribute::empty()).is_ok()
        } else {
            false
        }
    }

    /// Loads and executes the EFI image at `path`.
    pub fn load_and_start_image(path: &str) -> Status {
        if path == "sys:reboot" {
             // FIXME: Replace with proper runtime service call when ResetType symbol is found
            uefi::println!("MBL: Reboot requested. Halting...");
            loop {}
        }

        uefi::println!("MBL: Attempting boot: {}", path);

        // 1. Get FS Handles
        // We use loops/blocks to allow 'break' with error, or just nested ifs since ? returns Result
        // But since we want to return Status, let's wrap logic in a closure or internal function
        
        let inner_boot = || -> uefi::Result<Status> {
            let handle = uefi::boot::get_handle_for_protocol::<SimpleFileSystem>()?;
            let mut fs = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle)?;
            let mut root = fs.open_volume()?;

            let mut buf = [0u16; 256];
            let filename = CStr16::from_str_with_buf(path, &mut buf).map_err(|_| Status::INVALID_PARAMETER)?;

            let mut file_handle = root.open(filename, uefi::proto::media::file::FileMode::Read, FileAttribute::empty())?
                .into_regular_file()
                .ok_or(Status::NOT_FOUND)?;

            let mut info_buf = [0u8; 1024]; 
            let info = file_handle.get_info::<FileInfo>(&mut info_buf).map_err(|_| Status::ABORTED)?;
            let file_size = info.file_size();

            uefi::println!("MBL: Loading {} bytes...", file_size);
            
            let mut file_buffer = alloc::vec![0u8; file_size as usize];
            file_handle.read(&mut file_buffer).map_err(|_| Status::ABORTED)?;

            let parent_image_handle = uefi::boot::image_handle();
            let load_source = uefi::boot::LoadImageSource::FromBuffer {
                buffer: &file_buffer,
                file_path: None 
            };
            
            let image_handle = uefi::boot::load_image(parent_image_handle, load_source)?;
            
            uefi::println!("MBL: Image loaded. Starting execution...");
            uefi::boot::start_image(image_handle)?;
            
            Ok(Status::SUCCESS)
        };

        match inner_boot() {
            Ok(s) => s,
            Err(e) => {
                uefi::println!("MBL: Boot error: {:?}", e);
                e.status()
            }
        }
    }
}
