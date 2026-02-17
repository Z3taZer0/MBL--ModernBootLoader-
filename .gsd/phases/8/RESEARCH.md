# Research: Phase 8 (Customization Tooling)

## Problem: Manual JSON Editing is Fragile

Currently, users must manually edit `EFI/MBL/config.json`. This is error-prone (syntax errors crash bootloaders) and intimidating for non-technical users.

## Solution: A Dedicated GUI Configuration Tool

We need a simple, safe, and robust GUI application (`mbl-config.exe`) that runs on Windows (and potentially Linux) to manage the MBL bootloader installation.

### Architecture Choice: `egui` (Immediate Mode GUI)

- **Why?**:
  - Extremely lightweight (simple executable).
  - Native looking enough for utilities.
  - Rust-first (type safety across the stack if we share config structs).
  - Cross-platform by default (Windows/Linux/Web).
- **Alternatives**:
  - `Tauri` (Too heavy, requires webview).
  - `Iced` (Good, but slightly more boilerplate than egui).
  - `Slint` (We already use it for the bootloader! But `egui` is faster for simple forms). _Wait, using Slint for the config tool would be profound dogfooding..._
  - **Decision**: Let's stick to `egui` for the config tool for pure utility speed, unless we want to showcase the theme engine _in_ the config tool, in which case Slint is better. For now, `egui` is safer for a quick reliable utility.

### Key Features

1. **EFI Partition Mounter**: On Windows, the ESP is hidden. The tool needs Administrator privileges to run `mountvol Z: /s` or use the Windows API to access the volume.
2. **Schema Validation**: Ensure timeouts are positive integers, paths specific valid EFI separators (`\`), etc.
3. **Boot Order Management**: Simple Up/Down arrows to reorder entries.

### Roadmap

- **v0.1**: Edit `config.json` (Timeout, Default Entry).
- **v0.2**: Manage `custom_entries` (Add/Remove/Browse File).
- **v0.3**: Theme selection (if theme engine is implemented).
- **v0.4**: One-click "Update MBL Bootloader" (downloads latest binary and replaces file).

## Security Considerations

- The tool must run as Administrator to access the ESP on Windows.
- It should backup `config.json` before saving (`config.json.bak`).
