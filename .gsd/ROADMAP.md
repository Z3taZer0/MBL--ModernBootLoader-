# Roadmap

> Last updated: 2026-02-21

**Current Phase**: 7 -- Graphical Polish and Scaling
**Current Milestone**: `v0.1.0-beta.1` (Hardware Handover Stable)

## Completed Phases

### Phase 1: Foundation

Setup project structure, development environment (QEMU + OVMF), and a UEFI "Hello World" in Rust.

### Phase 2: Graphics and Slint Integration

Implemented a graphics driver using UEFI GOP and bridged it to Slint's software renderer.

### Phase 3: OS Discovery and Chainloading

Scanned the ESP for known `.efi` files and implemented the chainloading logic via `load_image` / `start_image`.

### Phase 4: Hardware Handover Logic

Implemented full Device Path construction for chainloading on physical hardware. This fixes child loader config resolution (e.g., GRUB finding `grub.cfg`).

### Phase 5: Distribution and Deployment Scripts

Created `deploy_internal.ps1` (internal ESP + NVRAM registration) and `deploy_usb.ps1` (removable USB) PowerShell scripts.

### Phase 6: Secure Boot Documentation

Documented the Shim + MokManager enrollment approach and manual hash enrollment via BIOS.

## Active Phase

### Phase 7: Graphical Polish and UI Scaling

- [x] Dynamic DPI detection and Slint scaling bridge (1.0x / 1.5x / 2.0x).
- [x] `no_std` BMP icon embedding and decoding (`icons` module).
- [x] Unified BMP decode function for 24-bit and 32-bit formats.
- [x] Code refactor: named constants, extracted helpers, removed dead code.
- [ ] Verify BMP transparency handling on hardware.
- [ ] Review remaining edge cases for 4K scaling.

## Future Phases

### Phase 8: Customization Tooling (MBL-Config)

Create a Windows GUI application to customize themes, icons, and boot order without editing JSON manually.

### Phase 9: Timeout Auto-Boot

Implement the countdown timer in the main loop that auto-boots the default entry after `config.timeout` seconds.
