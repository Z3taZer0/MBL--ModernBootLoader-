# Project State

> Last updated: 2026-02-21

## Current Position

- **Phase**: 7 -- Graphical Polish and Scaling
- **Task**: Code refactor complete; icon and scaling verification pending.
- **Milestone**: `v0.1.0-beta.1`

## Recent Changes (Refactor)

- Extracted `decode_bmp_rows` helper in `icons.rs` (eliminated DRY violation).
- Extracted `device_path_node_bytes` unsafe helper in `util.rs`.
- Extracted `dispatch_key_pair` helper in `input.rs`.
- Extracted `probe_known_paths` helper in `boot.rs`.
- Removed dead code: `PATH_LINUX_FALLBACK` (always filtered out by `bootx64` check).
- Removed unused `Rgb8Pixel` type alias from `platform.rs`.
- Named all magic constants across `icons.rs`, `util.rs`, `input.rs`, `config.rs`.
- Renamed `UefiLineRenderer` to `FrameBufferLineWriter` for clarity.
- Fixed typo in `gop.rs` doc comment.
- Updated all four PowerShell scripts to use `$env:USERPROFILE` instead of hardcoded user paths.
- Moved scripts into `scripts/` subdirectory.
- Cleaned `.logs/` directory of obsolete artifacts.
- `deploy_internal.ps1` now auto-detects Secure Boot and cleans up stale BCD entries.

## Accomplished

- UEFI GOP initialization and automatic resolution switching.
- Slint platform bridge with DPI-aware scaling (1.0x / 1.5x / 2.0x).
- `FrameBufferLineWriter` scanline renderer for GOP framebuffer.
- Keyboard navigation: Up, Down, Enter, Escape.
- ESP scanning for Windows, GRUB, Garuda, and Shell loaders.
- `config.json` parsing with serde (timeout, custom entries).
- Chainloading via `load_image` / `start_image` with full Device Path construction.
- `no_std` BMP icon embedding and unified 24/32-bit decoding.
- Deployment scripts for internal ESP, USB, and QEMU testing.
- Secure Boot documentation (Shim, MOK enrollment, manual hash enrollment).
- Hardware verification on Dell and Lenovo systems.
- Auto-detection of Secure Boot state in deploy_internal.ps1.
- Duplicate BCD entry prevention in deploy_internal.ps1.

## Next Steps

1. Verify BMP transparency rendering on physical hardware.
2. Test remaining 4K scaling edge cases.
3. Implement timeout auto-boot from `config.timeout`.
4. Plan Phase 8: MBL-Config GUI tool.
