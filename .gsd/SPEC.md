# Specification -- ModernBootLoader (MBL)

> Status: `FINALIZED`

## Purpose

A UEFI bootloader built from scratch in Rust that uses the Slint UI library to render a graphical boot menu. It targets `x86_64-unknown-uefi` systems and operates in a `no_std` / `no_main` environment.

## Goals

1. **Rust-native UEFI implementation** using the `uefi-rs` ecosystem for safe, memory-efficient firmware interaction.
2. **Slint-based UI** with a software renderer backend for modular, responsive interface rendering.
3. **Theme support** via a configuration file and future theme packages.
4. **Cross-platform installer** for Windows and Linux to manage ESP deployments.

## Non-Goals

- Legacy BIOS support. UEFI only.
- Full operating system functionality. MBL is strictly a chainloader.
- Non-x86_64 architectures (initial scope).

## Target Users

- Users managing multi-boot systems who want a custom boot menu.
- Linux distributions seeking a branded pre-boot experience.
- Users who want visual control over their bootloader.

## Constraints

- **UEFI environment**: Limited memory model, no OS abstractions, reliance on GOP and SimpleFileSystem protocols.
- **Rust / Slint on bare metal**: Requires a custom Slint `Platform` implementation backed by GOP.
- **ESP access**: Installation requires administrative / root privileges.

## Success Criteria

- [x] Compiles to a `.efi` executable that runs on real UEFI firmware and QEMU/OVMF.
- [x] Renders a Slint-based UI using GOP.
- [x] Discovers and chainloads at least one OS (Windows or Linux).
- [x] Installer copies the `.efi` to the ESP and registers it in NVRAM.
