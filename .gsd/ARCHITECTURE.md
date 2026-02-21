# Architecture

> Last updated: 2026-02-21

## Overview

MBL is a UEFI bootloader built with Rust (`no_std`) and the Slint UI framework. It renders a graphical boot menu via the UEFI Graphics Output Protocol, scans EFI System Partitions for known bootloaders, and chainloads the selected operating system.

```text
+---------------------------------------------+
|            main.rs (Entry Point)            |
++----------------------+----------------------+
|    BootManager       |    UefiPlatform      |
|    (Discovery +      |    (Slint Backend +  |
|     Chainloading)    |     Rendering)       |
++----------------------+----------------------+
|    Graphics (GOP)    |    SimpleFileSystem  |
|         Hardware Abstraction Layer          |
+---------------------------------------------+
```

## Modules

### Core Orchestrator (`src/main.rs`)

- Initializes UEFI services, GOP, and Slint platform.
- Loads configuration, discovers boot entries, and populates the UI model.
- Runs the main loop: poll input, render frame, check for boot selection.
- On selection, releases all hardware locks and transfers control.

### Boot Manager (`src/boot.rs`)

- Scans all mounted `SimpleFileSystem` handles for well-known EFI loader paths.
- Filters out MBL's own binary to prevent self-referencing.
- Appends custom entries from `config.json` and a "Reboot System" action.
- Chainloads via `load_image` / `start_image` with a fully-constructed Device Path.

### Configuration (`src/config.rs`)

- Deserializes `EFI\MBL\config.json` using `serde_json`.
- Falls back to `Config::default()` (timeout=10, no custom entries) on missing or invalid file.

### Graphics Abstraction (`src/gop.rs`)

- Opens the GOP protocol exclusively.
- Selects the highest-resolution mode by pixel count.
- Exposes raw framebuffer access, resolution, and stride.

### Icons (`src/icons.rs`)

- Embeds OS icons as BMP byte arrays via `include_bytes!`.
- Decodes 24-bit (BGR) and 32-bit (BGRA) uncompressed BMPs into Slint `Rgba8Pixel` buffers.
- Uses a unified `decode_bmp_rows` function for both formats.

### Input Handler (`src/input.rs`)

- Translates UEFI `Key` events (scan codes and printable characters) into Slint `WindowEvent` pairs.
- Maps: Up, Down, Escape (scan codes) and Enter (char code 13) to named Slint keys.

### Platform Bridge (`src/platform.rs`)

- Implements the Slint `Platform` trait for the UEFI environment.
- Provides DPI-aware scaling (1.0x / 1.5x / 2.0x based on horizontal resolution).
- Renders via `FrameBufferLineWriter`, which writes Slint's RGB output to the BGRA GOP framebuffer scanline-by-scanline.

### UI Layer (`src/ui.rs`)

- Re-exports Slint-generated components (`MainWindow`, `BootOption`).
- Maps `BootEntry` to `BootOption` with icon selection based on the entry name.

### Utilities (`src/util.rs`)

- File I/O: `read_file`, `read_file_from_handle`, `read_file_to_string`, `file_exists`.
- Device Path construction: `build_full_device_path` joins a partition path with a file-path media node.

## Data Flow

1. `main.rs` calls `Graphics::init()` to set the display resolution.
2. `load_config()` reads settings from the ESP.
3. `BootManager::scan()` probes all partitions for known loaders.
4. Discovered entries are mapped to `BootOption` structs and pushed into the Slint model.
5. The main loop polls `stdin.read_key()`, dispatches events to Slint via `handle_key_event()`.
6. `render()` draws dirty regions to the GOP framebuffer via `FrameBufferLineWriter`.
7. On boot selection, all protocols are released and `load_and_start_image()` transfers control.

## Integration Points

| Service  | Type          | Purpose                                                   |
| -------- | ------------- | --------------------------------------------------------- |
| GOP      | Hardware/UEFI | Graphics rendering                                        |
| STDIN    | Hardware/UEFI | Keyboard input                                            |
| SimpleFS | Hardware/UEFI | File access on ESP (config, loaders, icons at build time) |

## Technical Debt

- [ ] Hardcoded boot paths in `boot.rs` (should be configurable).
- [ ] No unit test framework for `no_std` UEFI targets.
- [ ] Timeout auto-boot is defined in config but not yet implemented in the main loop.

## Conventions

- **Naming**: `PascalCase` for structs and enums, `snake_case` for functions and variables, `SCREAMING_SNAKE_CASE` for constants.
- **Structure**: One module per responsibility.
- **Testing**: Manual integration via QEMU (`test_mbl.ps1`).
