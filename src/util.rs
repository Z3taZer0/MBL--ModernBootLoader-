//! # Utilities Module
//!
//! Common helper functions for UEFI filesystem I/O and EFI Device Path
//! construction.

use alloc::{string::String, vec::Vec};
use uefi::prelude::*;
use uefi::proto::device_path::{DevicePath, DevicePathNode};
use uefi::proto::media::file::{Directory, File, FileAttribute, FileInfo, FileMode};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::CStr16;

// ---------------------------------------------------------------------------
// Device Path constants
// ---------------------------------------------------------------------------

/// Device Path node type: End of Hardware Device Path.
const DP_END_TYPE: u8 = 0x7F;
/// Device Path node subtype: End of Entire Device Path.
const DP_END_SUBTYPE: u8 = 0xFF;
/// Device Path node type: Media.
const DP_MEDIA_TYPE: u8 = 0x04;
/// Device Path node subtype: File Path.
const DP_FILE_PATH_SUBTYPE: u8 = 0x04;
/// Size of a Device Path node header (Type + SubType + Length).
const DP_HEADER_SIZE: usize = 4;

// ---------------------------------------------------------------------------
// File I/O
// ---------------------------------------------------------------------------

/// Reads the entire content of a file as a byte vector from a specific
/// filesystem handle.
pub fn read_file_from_handle(handle: uefi::Handle, path: &str) -> uefi::Result<Vec<u8>> {
    let mut fs = uefi::boot::open_protocol_exclusive::<SimpleFileSystem>(handle)?;
    let mut root = fs.open_volume()?;

    let mut path_buf = [0u16; 256];
    let filename = CStr16::from_str_with_buf(path, &mut path_buf)
        .map_err(|_| Status::INVALID_PARAMETER)?;

    let file = root
        .open(filename, FileMode::Read, FileAttribute::empty())
        .map_err(|e| uefi::Error::from(e.status()))?;

    let mut regular_file = file.into_regular_file().ok_or(Status::NOT_FOUND)?;

    let mut info_buf = [0u8; 1024];
    let info = regular_file
        .get_info::<FileInfo>(&mut info_buf)
        .map_err(|_| Status::ABORTED)?;
    let size = info.file_size() as usize;

    let mut buffer = alloc::vec![0u8; size];
    regular_file.read(&mut buffer).map_err(|_| Status::ABORTED)?;

    Ok(buffer)
}

/// Reads a file as a byte vector using the image's own filesystem handle.
pub fn read_file(path: &str) -> uefi::Result<Vec<u8>> {
    let handle = uefi::boot::get_handle_for_protocol::<SimpleFileSystem>()?;
    read_file_from_handle(handle, path)
}

/// Reads a file and returns its content as a UTF-8 `String`.
pub fn read_file_to_string(path: &str) -> uefi::Result<String> {
    let buffer = read_file(path)?;
    String::from_utf8(buffer).map_err(|_| Status::INVALID_PARAMETER.into())
}

/// Returns `true` if the given path can be opened for reading on the volume.
pub fn file_exists(root: &mut Directory, path: &str) -> bool {
    let mut buf = [0u16; 256];
    if let Ok(filename) = CStr16::from_str_with_buf(path, &mut buf) {
        root.open(filename, FileMode::Read, FileAttribute::empty())
            .is_ok()
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// Device Path construction
// ---------------------------------------------------------------------------

/// Reads the raw bytes of a single `DevicePathNode`.
///
/// # Safety
/// Caller must ensure `node` points to a valid UEFI Device Path Node with
/// a correct length field.
unsafe fn device_path_node_bytes(node: &DevicePathNode) -> &[u8] {
    let ptr = node as *const DevicePathNode as *const u8;
    let header = core::slice::from_raw_parts(ptr, DP_HEADER_SIZE);
    let size = u16::from_le_bytes([header[2], header[3]]) as usize;
    core::slice::from_raw_parts(ptr, size)
}

/// Constructs a full EFI Device Path by joining a partition's existing path
/// with a file-path node pointing to the target binary.
///
/// This is critical for bootloaders like GRUB that resolve their own
/// configuration relative to their device path.
pub fn build_full_device_path(
    partition_handle: uefi::Handle,
    file_path: &str,
) -> uefi::Result<Vec<u8>> {
    let dp_proto =
        uefi::boot::open_protocol_exclusive::<DevicePath>(partition_handle)?;

    let mut full_dp_bytes = Vec::new();

    // 1. Copy partition nodes, excluding the terminal "End" node.
    for node in dp_proto.node_iter() {
        // SAFETY: Nodes from the firmware's device path are valid.
        let bytes = unsafe { device_path_node_bytes(node) };

        if bytes[0] == DP_END_TYPE && bytes[1] == DP_END_SUBTYPE {
            break;
        }
        full_dp_bytes.extend_from_slice(bytes);
    }

    // 2. Encode the file path as UTF-16
    let mut path_buf = [0u16; 256];
    let target_path = CStr16::from_str_with_buf(file_path, &mut path_buf)
        .map_err(|_| Status::INVALID_PARAMETER)?;
    let path_u16 = target_path.as_slice_with_nul();

    // 3. Append a FilePath media node (Type 0x04, Subtype 0x04)
    let node_len = (DP_HEADER_SIZE + path_u16.len() * 2) as u16;
    full_dp_bytes.push(DP_MEDIA_TYPE);
    full_dp_bytes.push(DP_FILE_PATH_SUBTYPE);
    full_dp_bytes.extend_from_slice(&node_len.to_le_bytes());

    for &codepoint in path_u16 {
        let value: u16 = codepoint.into();
        full_dp_bytes.extend_from_slice(&value.to_le_bytes());
    }

    // 4. Append terminal "End of Entire Device Path" node
    full_dp_bytes.extend_from_slice(&[DP_END_TYPE, DP_END_SUBTYPE, 0x04, 0x00]);

    Ok(full_dp_bytes)
}
