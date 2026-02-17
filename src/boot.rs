use alloc::{string::String, vec::Vec};
use uefi::{
    prelude::*,
    proto::media::fs::SimpleFileSystem,
    proto::device_path::DevicePath,
};

/// Path to the Windows Boot Manager EFI binary.
pub const PATH_WINDOWS: &str = "EFI\\Microsoft\\Boot\\bootmgfw.efi";
/// Path to the standard GRUB EFI binary on Linux systems.
pub const PATH_LINUX_GRUB: &str = "EFI\\GRUB\\grubx64.efi";
/// Fallback path for the default EFI bootloader.
pub const PATH_LINUX_FALLBACK: &str = "EFI\\BOOT\\BOOTX64.EFI";
/// Path to common UEFI shell or tools.
pub const PATH_SHELL: &str = "EFI\\Tools\\Shell.efi";

/// Path to various Linux flavors.
pub const PATH_GARUDA: &str = "EFI\\Garuda\\grubx64.efi";
pub const PATH_GARUDA_ALT: &str = "EFI\\garuda\\grubx64.efi";

/// Represents a bootable entry found on the system.
#[derive(Clone, Debug)]
pub struct BootEntry {
    /// Human-readable name of the operating system or tool.
    pub name: String,
    /// Internal EFI path to the loader.
    pub path: String,
    /// The EFI handle of the filesystem where the loader resides.
    pub handle: uefi::Handle,
}

/// Manages operating system discovery and chainloading.
pub struct BootManager;

impl BootManager {
    /// Scans all available file systems for known bootloaders.
    pub fn scan(config: Option<&crate::config::Config>) -> Vec<BootEntry> {
        let mut entries = Vec::new();

        // 1. Auto-Scan all partitions
        if let Ok(handles) = uefi::boot::find_handles::<SimpleFileSystem>() {
            for handle in handles {
                if let Ok(mut fs) = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                    if let Ok(mut root) = fs.open_volume() {
                        let known_paths = [
                            ("Windows Boot Manager", PATH_WINDOWS),
                            ("Garuda Linux", PATH_GARUDA),
                            ("Garuda Linux (Alt)", PATH_GARUDA_ALT),
                            ("Linux (GRUB)", PATH_LINUX_GRUB),
                            ("Linux (Fallback)", PATH_LINUX_FALLBACK),
                            ("Shell/Tool", PATH_SHELL),
                        ];

                        for (name, path) in known_paths {
                            // Filter out MBL itself
                            let lower_path = path.to_lowercase();
                            if lower_path.contains("mbl") || lower_path.contains("bootx64") {
                                continue;
                            }

                            if crate::util::file_exists(&mut root, path) {
                                entries.push(BootEntry {
                                    name: String::from(name),
                                    path: String::from(path),
                                    handle,
                                });
                            }
                        }
                    }
                }
            }
        }
        
        // 2. Add custom entries from configuration
        if let Some(cfg) = config {
            for entry in &cfg.custom_entries {
                entries.push(BootEntry {
                    name: entry.name.clone(),
                    path: entry.path.clone(),
                    handle: uefi::boot::image_handle(), 
                });
            }
        }
        
        // 3. Add system operations
        entries.push(BootEntry {
            name: String::from("Reboot System"),
            path: String::from("sys:reboot"),
            handle: uefi::boot::image_handle(),
        });

        entries
    }

    /// Internal helper: Performs the low-level steps to load and start an EFI image.
    ///
    /// 1. Reads the binary into memory.
    /// 2. Constructs a full DevicePath to the file.
    /// 3. Registers the image with the firmware and transfers control.
    fn load_image_impl(device_handle: uefi::Handle, file_path: &str) -> uefi::Result<Status> {
        // 1. Buffer binary into memory
        let file_buffer = crate::util::read_file_from_handle(device_handle, file_path)
            .map_err(|e| e.status())?;

        // 2. Build full DevicePath for context
        // This is crucial for loaders that need to know their own location (like GRUB).
        let full_dp_bytes = crate::util::build_full_device_path(device_handle, file_path)?;
        
        // Safe cast: Convert byte vector to DevicePath DST reference (required by uefi-rs)
        let device_path = unsafe { 
            let slice = full_dp_bytes.as_slice();
            &*(slice as *const [u8] as *const DevicePath)
        };

        // 3. Load the image with buffer + device path
        let parent_handle = uefi::boot::image_handle();
        let source = uefi::boot::LoadImageSource::FromBuffer {
            buffer: &file_buffer,
            file_path: Some(device_path),
        };

        uefi::println!("MBL: Passing control to image...");
        let image_handle = uefi::boot::load_image(parent_handle, source)?;
        
        // 4. Transfer Execution
        uefi::boot::start_image(image_handle)?;
        
        Ok(Status::SUCCESS)
    }

    /// Loads and executes an EFI image from a specific handle and path.
    pub fn load_and_start_image(handle: uefi::Handle, path: &str) -> Status {
        if path == "sys:reboot" {
            uefi::println!("MBL: System restart requested...");
            uefi::runtime::reset(uefi::runtime::ResetType::WARM, Status::SUCCESS, None);
        }

        uefi::println!("MBL: Locating loader: {}...", path);

        match Self::load_image_impl(handle, path) {
            Ok(s) => s,
            Err(e) => {
                uefi::println!("MBL FATAL: Load failed: {:?}", e);
                // On real hardware, we try to recover by returning to main loop or restarting
                e.status()
            }
        }
    }
}
