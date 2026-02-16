# ROADMAP.md

> **Current Phase**: Not started
> **Milestone**: v0.1.0-alpha (Proof of Concept)

## Must-Haves (from SPEC)

- [ ] Bootloader core in Rust (`uefi-rs`).
- [ ] Slint UI rendering via GOP.
- [ ] Basic OS discovery and chain-loading.
- [ ] Basic installer for Windows and Linux.

## Phases

### Phase 1: Foundation & Hello World

**Status**: ⬜ Not Started
**Objective**: Setup the project structure, development environment (QEMU), and a basic UEFI "Hello World" in Rust that clears the screen.
**Requirements**: REQ-01 (Environment Setup)

### Phase 2: Graphics & Slint Integration

**Status**: ⬜ Not Started
**Objective**: Implement a graphics driver using UEFI GOP and bridge it to Slint. Render a simple button.
**Requirements**: REQ-02 (UI Engine)

### Phase 3: OS Discovery & Chain-loading

**Status**: ⬜ Not Started
**Objective**: Scrawl the ESP for `.efi` files (Windows Boot Manager, Linux Kernels/GRUB) and implement the logic to jump to them.
**Requirements**: REQ-03 (Boot Logic)

### Phase 4: Theme Engine & Interaction

**Status**: ⬜ Not Started
**Objective**: Implement the modular theme engine allowing customization of Slint components via external files.
**Requirements**: REQ-04 (Customization)

### Phase 5: Distribution (Installer)

**Status**: ⬜ Not Started
**Objective**: Create the cross-platform Rust CLI for installing MBL to the ESP.
**Requirements**: REQ-05 (Distribution)

### Phase 6: Secure Boot & Real Metal Testing

**Status**: ⬜ Not Started
**Objective**: Enable booting on systems with Secure Boot enabled using the "Shim + Enroll Hash" method. Automate the "Zero-Risk" USB testing protocol.
**Requirements**: REQ-06 (Secure Boot), REQ-07 (Real Metal Deployment)
