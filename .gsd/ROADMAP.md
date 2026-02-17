# ROADMAP.md

> **Current Phase**: Phase 7: Graphical Polish & Scaling
> **Milestone**: v0.1.0-beta.1 (Hardware Handover Stable)

## Must-Haves (from SPEC)

- [x] Bootloader core in Rust (`uefi-rs`).
- [x] Slint UI rendering via GOP.
- [x] Basic OS discovery and chain-loading.
- [x] Basic installer for Windows and Linux.

## Phases

### Phase 1: Foundation & Hello World

**Status**: [Completed]
**Objective**: Setup the project structure, development environment (QEMU), and a basic UEFI "Hello World" in Rust.

### Phase 2: Graphics & Slint Integration

**Status**: [Completed]
**Objective**: Implement a graphics driver using UEFI GOP and bridge it to Slint.

### Phase 3: OS Discovery & Chain-loading

**Status**: [Completed]
**Objective**: Scrawl the ESP for `.efi` files and implement the logic to jump to them.

### Phase 4: Hardware Handover Logic

**Status**: [Completed]
**Objective**: Implement DevicePath construction for chainloading on physical hardware (fixes child config loading).

### Phase 5: Distribution & Deployment Scripts

**Status**: [Completed]
**Objective**: Create `deploy_internal.ps1` and `deploy_usb.ps1` for easy installation.

### Phase 6: Secure Boot Documentation

**Status**: [Completed]
**Objective**: Document the signing process and "Shim + Enroll Hash" method.

### Phase 7: Graphical Polish & UI Scaling

**Status**: [In Progress]
**Objective**: Implement high-performance graphical icons (no_std) and dynamic DPI scaling for 4K displays.

### Phase 8: Customization Tooling (MBL-Config)

**Status**: [Future]
**Objective**: Create a Windows GUI application to customize themes, icons, and boot orders without touching JSON.
