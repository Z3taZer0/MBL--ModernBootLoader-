#![no_main]
#![no_std]

use uefi::prelude::*;
use uefi_services::println;

#[entry]
fn main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    uefi_services::init(&mut system_table).unwrap();
    
    // Clear the screen
    system_table.stdout().clear().unwrap();
    
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  MBL: Modern Boot Loader Starting...");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    println!("Status: UEFI environment initialized successfully.");
    println!("Action: Exiting in 5 seconds for agent verification...");
    
    // Stall for 5 seconds
    system_table.boot_services().stall(5_000_000);
    
    Status::SUCCESS
}
