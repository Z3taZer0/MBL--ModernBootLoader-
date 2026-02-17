//! # Utilities Module
//!
//! Common helper functions and abstractions for the UEFI environment.

use alloc::{string::String, vec::Vec};
use uefi::prelude::*;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileInfo, Directory};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::proto::device_path::{DevicePath, DevicePathNode};
use uefi::CStr16;

/// Reads the entire content of a file into a Vec of bytes from a specific handle.
pub fn read_file_from_handle(handle: uefi::Handle, path: &str) -> uefi::Result<Vec<u8>> {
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

    Ok(buffer)
}

/// Reads the entire content of a file into a Vec of bytes from the image's own handle.
pub fn read_file(path: &str) -> uefi::Result<Vec<u8>> {
    let handle = uefi::boot::get_handle_for_protocol::<SimpleFileSystem>()?;
    read_file_from_handle(handle, path)
}

/// Reads a file and returns its content as a String.
pub fn read_file_to_string(path: &str) -> uefi::Result<String> {
    let buffer = read_file(path)?;
    String::from_utf8(buffer).map_err(|_| Status::INVALID_PARAMETER.into())
}

/// Checks if a specific file exists on a volume.
pub fn file_exists(root: &mut Directory, path: &str) -> bool {
    let mut buf = [0u16; 256];
    if let Ok(filename) = CStr16::from_str_with_buf(path, &mut buf) {
        root.open(filename, FileMode::Read, FileAttribute::empty()).is_ok()
    } else {
        false
    }
}

/// Manually constructs a full EFI Device Path by joining a partition's path
/// with a file-specific path node. This is critical for bootloaders (like GRUB)
/// to find their configuration files on real hardware.
///
/// This functions performs low-level byte manipulation to append a "FilePath" node
/// to the existing Device Path of the partition handle.
pub fn build_full_device_path(partition_handle: uefi::Handle, file_path: &str) -> uefi::Result<Vec<u8>> {
    let dp_proto = uefi::boot::open_protocol_exclusive::<DevicePath>(partition_handle)?;
    let mut full_dp_bytes = Vec::new();
    
    // 1. Copy partition nodes (skipping the existing terminal 'End' node)
    // We iterate over the nodes of the partition's device path and copy strictly the
    // valid path data.
    for node in dp_proto.node_iter() {
        let header = unsafe { core::slice::from_raw_parts(node as *const DevicePathNode as *const u8, 4) };
        let size = u16::from_le_bytes([header[2], header[3]]) as usize;
        let bytes = unsafe { core::slice::from_raw_parts(node as *const DevicePathNode as *const u8, size) };
        
        // 0x7F = End of Hardware Device Path, 0xFF = End of Entire Device Path
        if bytes[0] == 0x7F && bytes[1] == 0xFF {
            break;
        }
        full_dp_bytes.extend_from_slice(bytes);
    }

    // 2. Prepare the file path as UTF-16
    let mut path_buf = [0u16; 256];
    let target_path_efi = CStr16::from_str_with_buf(file_path, &mut path_buf)
        .map_err(|_| Status::INVALID_PARAMETER)?;
    let path_u16 = target_path_efi.as_slice_with_nul();
    
    // 3. Append FilePath node (Type 4: Media, Subtype 4: FilePath)
    // The length is 4 bytes (header) + length of UTF-16 string in bytes.
    let node_len = (4 + (path_u16.len() * 2)) as u16;
    full_dp_bytes.push(0x04); // Type: Media
    full_dp_bytes.push(0x04); // Subtype: FilePath
    full_dp_bytes.extend_from_slice(&node_len.to_le_bytes());
    
    for &c in path_u16 {
        let c_u16: u16 = c.into();
        full_dp_bytes.extend_from_slice(&c_u16.to_le_bytes());
    }

    // 4. Append Terminal 'End' node
    full_dp_bytes.extend_from_slice(&[0x7F, 0xFF, 0x04, 0x00]);
    
    Ok(full_dp_bytes)
}
