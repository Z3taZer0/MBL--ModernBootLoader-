# SPEC.md — ModernBootLoader (MBL)

> **Status**: `FINALIZED`

## Vision

Building a premium, modern UEFI bootloader from scratch in Rust that leverages the Slint UI library to provide a highly customizable, themeable, and visually stunning pre-boot environment.

## Goals

1. **Rust-Native UEFI Implementation**: A safe, memory-efficient bootloader built using the `uefi-rs` ecosystem.
2. **Premium UI with Slint**: Utilizing Slint for a modular, high-performance interface that supports modern design patterns (animations, responsive layouts).
3. **Extreme Themeability**: A theme engine that allows users to modify button appearances, positions, and utilities via a simple configuration or theme package.
4. **Cross-Platform Installer**: A CLI/GUI tool for Windows and Linux to manage installations and updates to the EFI System Partition (ESP).

## Non-Goals (Out of Scope)

- **Legacy BIOS support**: Targeting UEFI systems only.
- **Embedded OS**: This is a bootloader, not a full operating system; it will focus on chain-loading.
- **Support for non-x86_64 architectures**: Initial focus on x86_64 UEFI.

## Users

- **Customization Enthusiasts**: Users who want a bootloader that matches their OS aesthetic (e.g., Garuda, Arch).
- **Power Users**: Users needing a reliable, modern way to manage multiboot systems.
- **Linux Communities**: Distributions that want a branded, premium boot experience.

## Constraints

- **UEFI Environment Restrictions**: Limited memory access, no OS-level abstractions, reliance on UEFI protocols (GOP, SFSP).
- **Rust/Slint on Bare Metal**: Requires a custom Slint backend to interface with the UEFI Graphics Output Protocol (GOP).
- **ESP Access**: Requires administrative/root privileges for installation.

## Success Criteria

- [x] Successfully compiles to a `.efi` executable that runs on a real UEFI firmware or QEMU/OVMF.
- [x] Renders a Slint-based UI using the GOP.
- [x] Correctly identifies and chain-loads at least one OS (Windows or Linux).
- [x] Installer can copy the `.efi` to the ESP and register it in the NVRAM.
