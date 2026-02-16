# Modern Boot Loader (MBL)

MBL is a next-generation UEFI bootloader written in Rust, featuring a modern, Slint-based graphical user interface. It is designed to be lightweight, fast, and aesthetically pleasing.

## 🚀 Features

- **Modern UI**: Smooth animations and a clean design powered by Slint.
- **Auto-Discovery**: Automatically scans for Windows, Linux (GRUB/Fallback), and UEFI Shell.
- **Configurable**: extensive configuration via `EFI/MBL/config.json`.
- **Safety**: Written in Safe Rust with minimal unsafe blocks.

## 🛠 Prerequisites

- **Rust Toolchain**: Nightly channel required.
- **QEMU**: For testing and emulation.
- **OVMF**: UEFI firmware for QEMU.

## 📦 Building

1.  **Install Targets**:

    ```bash
    rustup target add x86_64-unknown-uefi
    rustup component add rust-src
    ```

2.  **Build**:

    ```bash
    cargo build --release
    ```

    The resulting binary will be at `target/x86_64-unknown-uefi/release/mbl.efi`.

## 💾 Installation

### For USB / Real Hardware:

1.  Format a USB stick as **FAT32**.
2.  Create the directory structure: `EFI/BOOT`.
3.  Copy `mbl.efi` to `EFI/BOOT/BOOTX64.EFI`.
4.  (Optional) Create configuration at `EFI/MBL/config.json`.

### For QEMU:

Use the provided `run.ps1` script or:

```powershell
qemu-system-x86_64 -bios ovmf/OVMF.fd -drive format=raw,file=fat:rw:target/esp -net none
```

## ⚙️ Configuration

Create a file named `config.json` in the `EFI/MBL/` directory of your ESP.

**Example `EFI/MBL/config.json`**:

```json
{
  "timeout": 10,
  "default_entry": "Windows Boot Manager",
  "custom_entries": [
    {
      "name": "My Custom Kernel",
      "path": "EFI\\Custom\\kernel.efi"
    },
    {
      "name": "MemTest86",
      "path": "EFI\\Tools\\memtest.efi"
    }
  ]
}
```

- **`timeout`**: Seconds to wait before auto-booting (default: 5).
- **`default_entry`**: Name of the entry to auto-select.
- **`custom_entries`**: Array of manual boot entries.

## 🤝 Contributing

Contributions are welcome! Please follow the `refactor.md` protocol for code quality.

## 📜 License

MIT License
