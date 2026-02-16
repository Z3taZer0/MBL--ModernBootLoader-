# Modern Boot Loader (MBL)

MBL is a next-generation UEFI bootloader written in Rust, featuring a modern, Slint-based graphical user interface. It is designed to be lightweight, fast, and aesthetically pleasing.

## 🚀 Features

- **Modern UI**: Smooth animations, glassmorphism, and a premium "Midnight Obsidian" theme powered by Slint.
- **Auto-Discovery**: Automatically scans all internal and external drives for Windows, Garuda Linux, Linux (GRUB/Fallback), and UEFI Shell.
- **Robust Chainloading**: Advanced handover protocol that releases hardware locks before jumping to the target OS.
- **Secure Boot Ready**: Designed for compatibility with Shim + MOK (Machine Owner Key) enrollment.
- **Configurable**: Simplified JSON configuration via `EFI/MBL/config.json`.
- **Zero-Risk Deployment**: Dedicated scripts for safe USB deployment without touching internal drives.

## 🛠 Prerequisites

- **Rust Toolchain**: `x86_64-unknown-uefi` target required.
- **QEMU**: For testing and emulation.
- **OVMF**: UEFI firmware for QEMU (Place `OVMF.fd` in the `ovmf/` directory).

## 📦 Getting Started

### 1. Toolchain Setup

```powershell
rustup target add x86_64-unknown-uefi
rustup component add rust-src
```

### 2. Building

```powershell
cargo build --release
```

The resulting binary will be at `target/x86_64-unknown-uefi/release/mbl.efi`.

## 🧪 Testing and Development

### Automated QEMU Test

The project includes a robust testing script that creates a virtualized EFI environment:

```powershell
./test_mbl.ps1
```

This script:

1. Builds the latest release.
2. Prepares a dummy ESP with Windows and Linux placeholders.
3. Launches QEMU with serial debugging and a 1920x1080 display.
4. Allows for one-click deployment to a USB drive (Ventoy) after verification.

## 💾 Installation & Deployment

### "Zero-Risk" USB Deployment (Recommended)

To test MBL on real hardware without risk to your internal OS:

```powershell
./deploy_usb.ps1
```

Follow the prompts to select your USB drive (standard partition or Ventoy).

### Internal Drive Installation (Direct Boot)

To install MBL directly on your system's EFI partition and make it the default bootloader:

1. Open **PowerShell or CMD as Administrator**.
2. Run the deployment script:
   ```powershell
   ./deploy_internal.ps1
   ```
   This script will mount your EFI partition (e.g., to `Z:`), copy the binaries, and register MBL as the primary boot entry in your UEFI Firmware.

### Manual Installation

1. Format a USB stick or partition as **FAT32**.
2. Create the directory structure: `EFI/BOOT`.
3. Copy `mbl.efi` to `EFI/BOOT/BOOTX64.EFI`.
4. (Optional) Create configuration at `EFI/MBL/config.json`.

## 🎨 UI Customization

**Status**: An official customization tool/software is planned for a future release to allow easy theme and icon tweaking.

For the determined users: You can currently customize the UI by modifying `ui/main.slint` and rebuilding the project. Note that this requires a working Rust toolchain.

## ⚙️ Configuration

Create a file named `config.json` in the `EFI/MBL/` directory of your ESP.

**Example `EFI/MBL/config.json`**:

```json
{
  "timeout": 10,
  "default_entry": "Windows Boot Manager",
  "custom_entries": [
    {
      "name": "My Custom OS",
      "path": "EFI\\Custom\\boot.efi"
    }
  ]
}
```

## 🔐 Secure Boot

MBL supports Secure Boot via the Shim + MOK (Machine Owner Key) method.
For detailed instructions on enrolling keys, see [SECURE_BOOT.md](./SECURE_BOOT.md).

## 🤝 Protocol

Please follow the `refactor.md` protocol for code quality and commit formatting.

## 📜 License

MIT License
