//! # Modern Boot Loader (MBL)
//!
//! A premium UEFI bootloader written in Rust, focusing on aesthetics and modularity.
//! This core module handles the initial UEFI handover and system initialization.

#![no_main]
#![no_std]

use uefi::prelude::*;
use uefi_services::println;

/// The entry point for the UEFI application.
///
/// # Arguments
/// * `handle`: The firmware-allocated handle for the EFI image.
/// * `system_table`: A pointer to the EFI System Table.
#[entry]
fn main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Initialize the UEFI services (logging, memory allocation, etc.)
    uefi_services::init(&mut system_table).unwrap();
    
    // Clear the screen to provide a clean slate for the bootloader UI
    system_table.stdout().clear().unwrap();
    
    display_greeting();
    
    // For Phase 1, we exit after a short delay for verification
    wait_for_verification(&system_table);
    
    Status::SUCCESS
}

/// Displays the MBL splash greeting in the console.
fn display_greeting() {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  MBL: Modern Boot Loader Starting...");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    println!("Status: UEFI environment initialized successfully.");
    println!("Action: Initializing graphics drivers (Phase 2)...");
}

/// Stalls the processor for a fixed duration to allow for verification.
///
/// # Arguments
/// * `system_table`: Reference to the EFI system table for boot services access.
fn wait_for_verification(system_table: &SystemTable<Boot>) {
    const FIVE_SECONDS_IN_MICROSECONDS: u64 = 5_000_000;
    
    system_table.boot_services().stall(FIVE_SECONDS_IN_MICROSECONDS as usize);
}

// Note: #[panic_handler] is provided by the `uefi-services` crate.
