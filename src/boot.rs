use alloc::{string::String, vec::Vec};
use uefi::{
    prelude::*,
    proto::{
        media::file::{Directory, File, FileAttribute, FileInfo},
        media::fs::SimpleFileSystem,
    },
    CStr16,
};

/// Path to the Windows Boot Manager EFI binary.
pub const PATH_WINDOWS: &str = "EFI\\Microsoft\\Boot\\bootmgfw.efi";
/// Path to the standard GRUB EFI binary on Linux systems.
pub const PATH_LINUX_GRUB: &str = "EFI\\GRUB\\grubx64.efi";
/// Fallback path for the default EFI bootloader.
pub const PATH_LINUX_FALLBACK: &str = "EFI\\BOOT\\BOOTX64.EFI";
/// Path to common UEFI shell or tools.
pub const PATH_SHELL: &str = "EFI\\Tools\\Shell.efi";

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
    /// 
    /// This method iterates through all handles supporting `SimpleFileSystem`
    /// and matches files against a predefined list of "well-known" paths.
    pub fn scan(config: Option<&crate::config::Config>) -> Vec<BootEntry> {
        let mut entries = Vec::new();

        // 1. Auto-Scan all partitions
        if let Ok(handles) = uefi::boot::find_handles::<SimpleFileSystem>() {
            for handle in handles {
                if let Ok(mut fs) = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                    if let Ok(mut root) = fs.open_volume() {
                        let known_paths = [
                            ("Windows Boot Manager", PATH_WINDOWS),
                            ("Linux (GRUB)", PATH_LINUX_GRUB),
                            ("Linux (Fallback)", PATH_LINUX_FALLBACK),
                            ("Shell/Tool", PATH_SHELL),
                            ("Garuda Linux", "EFI\\Garuda\\grubx64.efi"),
                            ("Garuda Linux (Alt)", "EFI\\garuda\\grubx64.efi"),
                        ];

                        for (name, path) in known_paths {
                            // Filter out MBL itself to avoid self-boot recursion
                            let lower_path = path.to_lowercase();
                            if lower_path.contains("mbl") || lower_path.contains("bootx64") {
                                continue;
                            }

                            if Self::check_file(&mut root, path) {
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
                // For custom entries, we attempt to find them on the same drive as MBL first.
                // In a production scenario, we should ideally verify existence across all drives.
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

    /// Checks if a file exists at the given path on the provided volume.
    fn check_file(root: &mut Directory, path: &str) -> bool {
        let mut buf = [0u16; 256];
        if let Ok(filename) = CStr16::from_str_with_buf(path, &mut buf) {
             root.open(filename, uefi::proto::media::file::FileMode::Read, FileAttribute::empty()).is_ok()
        } else {
            false
        }
    }

    /// Loads and executes an EFI image from a specific handle and path.
    /// 
    /// This performs the "handover" or "chainloading" process. It carefully
    /// opens the filesystem, reads the image into memory, and transfers
    /// execution control to the child EFI application.
    pub fn load_and_start_image(handle: uefi::Handle, path: &str) -> Status {
        if path == "sys:reboot" {
            uefi::println!("MBL: System restart requested...");
            uefi::runtime::reset(uefi::runtime::ResetType::WARM, Status::SUCCESS, None);
        }

        uefi::println!("MBL: Transferring control to {}...", path);

        let inner_boot = |target_handle: uefi::Handle, target_path: &str| -> uefi::Result<Status> {
            // Step 1: Access targeted partition
            let mut fs = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(target_handle).map_err(|e| {
                uefi::println!("MBL ERROR: Partition access denied: {:?}", e);
                e
            })?;

            let mut root = fs.open_volume()?;
            
            // Step 2: Locate and open loader file
            let mut path_buf = [0u16; 256];
            let filename = CStr16::from_str_with_buf(target_path, &mut path_buf)
                .map_err(|_| Status::INVALID_PARAMETER)?;
            
            let file = root.open(filename, uefi::proto::media::file::FileMode::Read, FileAttribute::empty())?;
            let mut file_handle = file.into_regular_file().ok_or(Status::NOT_FOUND)?;

            // Step 3: Read image into memory
            let mut info_buf = [0u8; 1024]; 
            let info = file_handle.get_info::<FileInfo>(&mut info_buf).map_err(|_| Status::ABORTED)?;
            let file_size = info.file_size();

            uefi::println!("MBL: Buffering image ({} KB)...", file_size / 1024);
            let mut file_buffer = alloc::vec![0u8; file_size as usize];
            file_handle.read(&mut file_buffer).map_err(|_| Status::ABORTED)?;

            // Step 4: Drop local handles before handover to child
            core::mem::drop(file_handle);
            core::mem::drop(root);
            core::mem::drop(fs);

            // Step 5: Load and execute image
            let parent_image_handle = uefi::boot::image_handle();
            let load_source = uefi::boot::LoadImageSource::FromBuffer {
                buffer: &file_buffer,
                file_path: None 
            };
            
            let image_handle = uefi::boot::load_image(parent_image_handle, load_source)?;
            
            uefi::println!("MBL: Image loaded. Jumping to entry point...");
            uefi::boot::start_image(image_handle)?;
            
            Ok(Status::SUCCESS)
        };

        match inner_boot(handle, path) {
            Ok(s) => s,
            Err(e) => {
                uefi::println!("MBL FATAL: Handover failed for {}: {:?}", path, e);
                e.status()
            }
        }
    }
}
