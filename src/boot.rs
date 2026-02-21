//! # Boot Manager Module
//!
//! Manages operating system discovery on the EFI System Partition (ESP) and
//! handles chainloading of selected EFI images.

use alloc::{string::String, vec::Vec};
use uefi::{
    prelude::*,
    proto::device_path::DevicePath,
    proto::media::fs::SimpleFileSystem,
};

// ---------------------------------------------------------------------------
// Well-known EFI loader paths
// ---------------------------------------------------------------------------

/// Windows Boot Manager.
pub const PATH_WINDOWS: &str = "EFI\\Microsoft\\Boot\\bootmgfw.efi";
/// Standard GRUB binary on Linux systems.
pub const PATH_LINUX_GRUB: &str = "EFI\\GRUB\\grubx64.efi";
/// UEFI Shell / Tools partition.
pub const PATH_SHELL: &str = "EFI\\Tools\\Shell.efi";
/// Garuda Linux GRUB (title-case).
pub const PATH_GARUDA: &str = "EFI\\Garuda\\grubx64.efi";
/// Garuda Linux GRUB (lower-case variant).
pub const PATH_GARUDA_ALT: &str = "EFI\\garuda\\grubx64.efi";

/// Internal pseudo-path used to signal a system reboot.
const PSEUDO_PATH_REBOOT: &str = "sys:reboot";

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

/// A bootable entry discovered on (or configured for) the system.
#[derive(Clone, Debug)]
pub struct BootEntry {
    /// Human-readable label of the operating system or tool.
    pub name: String,
    /// EFI file path to the loader binary (or a `sys:` pseudo-path).
    pub path: String,
    /// EFI handle of the filesystem partition where the loader resides.
    pub handle: uefi::Handle,
}

// ---------------------------------------------------------------------------
// Boot Manager
// ---------------------------------------------------------------------------

/// Stateless service for OS discovery and chainloading.
pub struct BootManager;

impl BootManager {
    /// Scans all available file systems for known bootloaders and appends
    /// entries from the user configuration.
    ///
    /// The scan deliberately filters out paths containing `mbl` to avoid
    /// adding the bootloader itself as a boot option.
    pub fn scan(config: Option<&crate::config::Config>) -> Vec<BootEntry> {
        let mut entries = Vec::new();

        // 1. Auto-scan all mounted ESP partitions
        if let Ok(handles) = uefi::boot::find_handles::<SimpleFileSystem>() {
            for handle in handles {
                if let Ok(mut fs) =
                    uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle)
                {
                    if let Ok(mut root) = fs.open_volume() {
                        Self::probe_known_paths(&mut root, handle, &mut entries);
                    }
                }
            }
        }

        // 2. Append custom entries from configuration
        if let Some(cfg) = config {
            for entry in &cfg.custom_entries {
                entries.push(BootEntry {
                    name: entry.name.clone(),
                    path: entry.path.clone(),
                    handle: uefi::boot::image_handle(),
                });
            }
        }

        // 3. Append system operations
        entries.push(BootEntry {
            name: String::from("Reboot System"),
            path: String::from(PSEUDO_PATH_REBOOT),
            handle: uefi::boot::image_handle(),
        });

        entries
    }

    /// Checks a partition root directory for a set of well-known EFI loader
    /// paths and pushes any matches into `entries`.
    fn probe_known_paths(
        root: &mut uefi::proto::media::file::Directory,
        handle: uefi::Handle,
        entries: &mut Vec<BootEntry>,
    ) {
        let known_paths: &[(&str, &str)] = &[
            ("Windows Boot Manager", PATH_WINDOWS),
            ("Garuda Linux",         PATH_GARUDA),
            ("Garuda Linux (Alt)",   PATH_GARUDA_ALT),
            ("Linux (GRUB)",         PATH_LINUX_GRUB),
            ("Shell/Tool",           PATH_SHELL),
        ];

        for &(name, path) in known_paths {
            // Skip MBL's own binary to prevent self-referencing loops.
            if path.to_lowercase().contains("mbl") {
                continue;
            }

            if crate::util::file_exists(root, path) {
                entries.push(BootEntry {
                    name: String::from(name),
                    path: String::from(path),
                    handle,
                });
            }
        }
    }

    /// Loads and starts an EFI image from the given handle and path.
    ///
    /// If `path` equals the reboot pseudo-path, the system performs a
    /// warm reset instead.
    pub fn load_and_start_image(handle: uefi::Handle, path: &str) -> Status {
        if path == PSEUDO_PATH_REBOOT {
            uefi::println!("MBL: System restart requested...");
            uefi::runtime::reset(uefi::runtime::ResetType::WARM, Status::SUCCESS, None);
        }

        uefi::println!("MBL: Locating loader: {}...", path);

        match Self::load_image_impl(handle, path) {
            Ok(status) => status,
            Err(e) => {
                uefi::println!("MBL FATAL: Load failed: {:?}", e);
                e.status()
            }
        }
    }

    /// Low-level helper that reads an EFI binary into memory, constructs a
    /// full `DevicePath`, registers it with the firmware, and transfers control.
    fn load_image_impl(device_handle: uefi::Handle, file_path: &str) -> uefi::Result<Status> {
        // 1. Buffer the target binary into memory
        let file_buffer = crate::util::read_file_from_handle(device_handle, file_path)
            .map_err(|e| e.status())?;

        // 2. Build a full DevicePath (partition + file) so that loaders like
        //    GRUB can locate their own configuration files.
        let full_dp_bytes = crate::util::build_full_device_path(device_handle, file_path)?;

        // SAFETY: Reinterpret the byte vector as a DevicePath DST reference.
        // The bytes were constructed by `build_full_device_path` to be a valid
        // UEFI device-path structure.
        let device_path = unsafe {
            let slice = full_dp_bytes.as_slice();
            &*(slice as *const [u8] as *const DevicePath)
        };

        // 3. Load the image via UEFI boot services
        let parent_handle = uefi::boot::image_handle();
        let source = uefi::boot::LoadImageSource::FromBuffer {
            buffer: &file_buffer,
            file_path: Some(device_path),
        };

        uefi::println!("MBL: Passing control to image...");
        let image_handle = uefi::boot::load_image(parent_handle, source)?;

        // 4. Transfer execution
        uefi::boot::start_image(image_handle)?;

        Ok(Status::SUCCESS)
    }
}
