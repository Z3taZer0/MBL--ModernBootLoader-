# Modern Boot Loader (MBL)

MBL is a UEFI bootloader implemented in Rust that uses the Slint UI framework for its graphical interface. It initializes hardware via the Graphics Output Protocol (GOP), scans EFI System Partitions for bootable binaries, and chainloads operating systems. The target architecture is `x86_64-unknown-uefi`.

## Prerequisites

- Rust stable toolchain (2021 edition) with the `x86_64-unknown-uefi` target installed.
- `rust-src` component (for core library cross-compilation).
- QEMU (`qemu-system-x86_64`) for virtualized testing.
- OVMF UEFI firmware binary at `./ovmf/OVMF.fd`.
- Windows 10/11 host (PowerShell 5.1+) for the deployment and test scripts.

## Project Structure

```text
MBL/
├── .cargo/
│   └── config.toml          # Sets default build target to x86_64-unknown-uefi
├── .gsd/                     # Project documentation (architecture, roadmap, spec)
├── .logs/                    # Build and debug log artifacts (gitignored)
├── assets/
│   ├── windows.bmp           # 32x32 OS icon (Windows)
│   ├── garuda.bmp            # 32x32 OS icon (Garuda Linux)
│   ├── linux.bmp             # 32x32 OS icon (generic Linux)
│   ├── reboot.bmp            # 32x32 system action icon
│   └── fallback.bmp          # 32x32 fallback icon
├── ovmf/
│   └── OVMF.fd               # UEFI firmware for QEMU (gitignored)
├── scripts/
│   ├── run.ps1               # Debug build + QEMU launch (nographic)
│   ├── test_mbl.ps1          # Release build + QEMU launch (graphical)
│   ├── deploy_internal.ps1   # Install to internal ESP + NVRAM registration
│   └── deploy_usb.ps1        # Deploy to removable USB drive
├── src/
│   ├── main.rs               # Entry point: init, main loop, shutdown sequence
│   ├── boot.rs               # OS discovery and EFI image chainloading
│   ├── config.rs             # JSON configuration loading from ESP
│   ├── gop.rs                # Graphics Output Protocol abstraction
│   ├── icons.rs              # Compile-time BMP icon embedding and decoding
│   ├── input.rs              # UEFI keyboard to Slint event bridge
│   ├── platform.rs           # Slint Platform trait implementation for UEFI
│   ├── ui.rs                 # Slint component re-exports and BootEntry mapping
│   └── util.rs               # Filesystem I/O and Device Path construction
├── ui/
│   ├── main.slint            # Slint UI definition (layout, components, bindings)
│   └── Outfit-Medium.ttf     # Embedded font
├── build.rs                  # Slint code generation build script
├── Cargo.toml                # Package manifest and dependencies
├── rust-toolchain.toml       # Pinned toolchain channel and targets
├── SECURE_BOOT.md            # Secure Boot enrollment guide
└── README.md                 # This file
```

## Installation

```bash
# 1. Add the UEFI build target
rustup target add x86_64-unknown-uefi

# 2. Add the rust-src component (required for core library compilation)
rustup component add rust-src

# 3. Build the release binary
cargo build --release
```

The compiled EFI binary is output to:

```text
target/x86_64-unknown-uefi/release/mbl.efi
```

## Configuration

MBL reads its configuration from `EFI/MBL/config.json` on the ESP. If the file is missing or contains invalid JSON, MBL falls back to default values.

| Variable         | Type    | Default | Description                                                                |
| ---------------- | ------- | ------- | -------------------------------------------------------------------------- |
| `timeout`        | Integer | `10`    | Seconds to wait before auto-booting the default entry.                     |
| `custom_entries` | Array   | `[]`    | List of manual boot entry objects `{ "name": "...", "path": "EFI\\..." }`. |

Example `config.json`:

```json
{
  "timeout": 10,
  "custom_entries": [{ "name": "Arch Linux", "path": "EFI\\arch\\grubx64.efi" }]
}
```

## Usage

### Simulation (QEMU)

Build in release mode and launch a graphical QEMU session with simulated OS entries:

```powershell
.\scripts\test_mbl.ps1
```

Build in debug mode and launch a headless serial-only session:

```powershell
.\scripts\run.ps1
```

### USB Deployment

Deploy MBL to a removable USB drive for testing on physical hardware:

```powershell
# Standard mode
.\scripts\deploy_usb.ps1 -DriveLetter E

# With Secure Boot support (requires shim binaries in tools/secure_boot/)
.\scripts\deploy_usb.ps1 -DriveLetter E -SecureBoot
```

### Internal Installation

Mount the ESP and register MBL as the primary bootloader in UEFI NVRAM. Requires Administrator privileges:

```powershell
# Standard mode (auto-detects Secure Boot)
.\scripts\deploy_internal.ps1

# Force Secure Boot shim chain
.\scripts\deploy_internal.ps1 -SecureBoot

# Force standard mode even with Secure Boot active
.\scripts\deploy_internal.ps1 -ForceNoSecureBoot
```

## Testing

This project uses manual integration testing via QEMU. There is no unit test framework due to the `no_std` UEFI target constraints.

```powershell
# Verify compilation (no linking)
cargo check --target x86_64-unknown-uefi

# Full integration test (build + QEMU)
.\scripts\test_mbl.ps1
```

## Keyboard Controls

| Key              | Action                        |
| ---------------- | ----------------------------- |
| Up / Down arrows | Navigate between boot entries |
| Enter            | Boot the selected entry       |
| Escape           | Reboot the system             |
