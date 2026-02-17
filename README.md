# Modern Boot Loader (MBL)

MBL is a UEFI bootloader implemented in Rust that utilizes the Slint UI framework for its graphical interface. It handles hardware initialization via the Graphics Output Protocol (GOP), scans the EFI System Partition (ESP) for bootable binaries, and manages the chainloading process for operating systems.

## Prerequisites

- **Rust Toolchain**: Stable channel (2021 edition).
- **Target Architecture**: `x86_64-unknown-uefi`.
- **Virtualization**: QEMU `qemu-system-x86_64`.
- **Firmware**: OVMF UEFI firmware (located at `./ovmf/OVMF.fd`).

## Installation

Execute the following commands to initialize the build environment and compile the binary:

```powershell
# Add the UEFI build target
rustup target add x86_64-unknown-uefi

# Add source component for core library compilation
rustup component add rust-src

# Compile the release binary
cargo build --release
```

The compiled binary is output to `target/x86_64-unknown-uefi/release/mbl.efi`.

## Configuration

MBL reads configuration from `EFI/MBL/config.json` on the ESP.

| Variable         | Type    | Default | Description                                                                      |
| ---------------- | ------- | ------- | -------------------------------------------------------------------------------- |
| `timeout`        | Integer | `10`    | Seconds to wait before automatically booting the default entry.                  |
| `default_entry`  | String  | `""`    | Exact name of the boot entry to auto-select.                                     |
| `custom_entries` | Array   | `[]`    | List of manual boot entry objects `{ "name": "Label", "path": "Path\\To.efi" }`. |

## Usage

### Simulation

To build the kernel and launch a virtualized UEFI session in QEMU:

```powershell
.\test_mbl.ps1
```

### USB Deployment

To verify on physical hardware without modifying the internal drive:

```powershell
# Syntax: .\deploy_usb.ps1 -DriveLetter <Drive> [-SecureBoot]
.\deploy_usb.ps1 -DriveLetter E
```

### Internal Installation

To mount the ESP and register MBL as the primary bootloader in NVRAM (Requires Administrator):

```powershell
.\deploy_internal.ps1
```

## Testing

To verify compilation and run the integration test suite:

```powershell
# Verify syntax and dependencies
cargo check --target x86_64-unknown-uefi

# Run full system integration test (Simulated Hardware)
.\test_mbl.ps1
```
