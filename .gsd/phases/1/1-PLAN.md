---
phase: 1
plan: 1
wave: 1
---

# Plan 1.1: Foundation & Hello Rust UEFI

## Objective
Establish a reproducible Rust development environment for UEFI development and create a minimal "Hello World" EFI application that runs in QEMU.

## Context
- .gsd/SPEC.md
- .gsd/ROADMAP.md

## Tasks

<task type="auto">
  <name>Initialize Workspace & Environment</name>
  <files>Cargo.toml, rust-toolchain.toml, .cargo/config.toml</files>
  <action>
    - Initialize a new Cargo workspace.
    - Set up the `x86_64-unknown-uefi` target.
    - Configure `.cargo/config.toml` for the UEFI target and runner (if possible).
    - Add `uefi` and `uefi-services` dependencies.
  </action>
  <verify>cargo build --target x86_64-unknown-uefi</verify>
  <done>Successful compilation to a .efi file.</done>
</task>

<task type="auto">
  <name>Implement UEFI Hello World</name>
  <files>src/main.rs</files>
  <action>
    - Create a `#![no_std]` and `#![no_main]` entry point.
    - Use `uefi_services::init` to set up logging/printing.
    - Print "MBL: Modern Boot Loader Starting..." to the console.
    - Loop infinitely or wait for a key to prevent reboot.
  </action>
  <verify>cargo build</verify>
  <done>Entry point is correctly defined and binary builds without errors.</done>
</task>

<task type="auto">
  <name>Setup QEMU Emulator Runner</name>
  <files>Makefile or Taskfile.yml, ovmf/</files>
  <action>
    - Download/Locate OVMF firmware files for QEMU.
    - Create a script/Makefile to launch QEMU with the compiled EFI file.
    - Use a virtual FAT drive for QEMU to load the EFI.
  </action>
  <verify>make run</verify>
  <done>QEMU boots and displays the "MBL: Modern Boot Loader Starting..." message.</done>
</task>

## Success Criteria
- [ ] Code compiles for the `x86_64-unknown-uefi` target.
- [ ] EFI binary is generated in the `target` directory.
- [ ] Project can be launched in QEMU with a single command.
- [ ] Output is visible in the QEMU terminal.
