---
phase: 6
plan: 2
wave: 1
---

# Plan 6.2: Secure Boot Compatibility

## Objective

Enable MBL to successfully boot on systems where Secure Boot is enabled by providing a "Shim" setup and instructions for MOK (Machine Owner Key) enrollment.

## Context

- .gsd/phases/6/RESEARCH.md
- deploy_usb.ps1 (created in Plan 6.1)

## Tasks

<task type="auto">
  <name>Add Secure Boot support to deploy_usb.ps1</name>
  <files>deploy_usb.ps1</files>
  <action>
    Update the deployment script to support a --secure-boot flag.
    If flag is set:
    1. Look for 'shimx64.efi' and 'mmx64.efi' in a new 'tools/secure_boot' folder.
    2. Copy shimx64.efi to EFI\BOOT\BOOTX64.EFI.
    3. Copy mbl.efi to EFI\BOOT\grubx64.efi (the default for Shim).
    4. Copy mmx64.efi to EFI\BOOT\mmx64.efi.
  </action>
  <verify>Get-Content deploy_usb.ps1 | Select-String "secure-boot"</verify>
  <done>Script supports shim-based deployment.</done>
</task>

<task type="auto">
  <name>Create SECURE_BOOT.md documentation</name>
  <files>SECURE_BOOT.md</files>
  <action>
    Create a guide for the user on how to "Enroll Hash" using the MOK Manager when MBL fails to boot with Secure Boot ON.
    Step-by-step:
    1. Boot with Shim.
    2. When "Access Denied" or "Shim UEFI key management" appears.
    3. Select "Enroll Hash".
    4. Browse to EFI/BOOT/grubx64.efi.
    5. Confirm and Reboot.
  </action>
  <verify>ls SECURE_BOOT.md</verify>
  <done>Clear documentation for the user provided.</done>
</task>

## Success Criteria

- [ ] Script handles Shim deployment structure.
- [ ] User guide for MOK enrollment is complete.
