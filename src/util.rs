//! # Utilities Module
//!
//! Common helper functions and abstractions for the UEFI environment.

use alloc::{string::String, vec::Vec};
use uefi::prelude::*;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileInfo, Directory};
use uefi::proto::media::fs::SimpleFileSystem;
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
