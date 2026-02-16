---
phase: 6
plan: 1
wave: 1
---

# Plan 6.1: Zero-Risk USB Deployment

## Objective

Create an automated deployment script that implements the "Zero-Risk" testing protocol, allowing the user to safely test MBL from a USB drive (including Ventoy) without touching their internal HDD.

## Context

- .gsd/phases/6/RESEARCH.md
- User-provided "Zero-Risk" protocol image
- Existing `run.ps1` (for build logic)

## Tasks

<task type="auto">
  <name>Create deploy_usb.ps1 script</name>
  <files>deploy_usb.ps1</files>
  <action>
    Create a robust PowerShell script that:
    1. Detects connected Removable drives (USB).
    2. Prompts the user to select a target drive.
    3. Builds MBL in --release mode.
    4. Creates the structure EFI\BOOT on the target drive.
    5. Copies and renames mbl.efi to BOOTX64.EFI.
    6. (Optional) Copies a 'config.json' to EFI\MBL on the USB.
    - WHAT TO AVOID: Writing to C: or any non-removable drive.
    - WHY: To ensure "Zero-Risk" as per protocol.
  </action>
  <verify>ls deploy_usb.ps1</verify>
  <done>The script exists and has safeguard checks for removable drives.</done>
</task>

<task type="auto">
  <name>Implement Release-Build optimization</name>
  <files>Cargo.toml</files>
  <action>
    Add a [profile.release] section to Cargo.toml to ensure the binary is as small and fast as possible for real hardware.
    - Set: lto = true, opt-level = 'z', panic = 'abort'
  </action>
  <verify>cargo build --release</verify>
  <done>Cargo.toml has optimized release profile.</done>
</task>

## Success Criteria

- [ ] Script `deploy_usb.ps1` created and functional.
- [ ] Release binary builds successfully.
- [ ] User can deploy to USB with a single command.
