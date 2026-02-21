# Secure Boot Guide

This document describes methods for running MBL on systems with Secure Boot enabled.

## Method 1: Ventoy USB

If using a Ventoy-prepared USB drive:

1. Copy `target/x86_64-unknown-uefi/release/mbl.efi` to the Ventoy data partition.
2. Reboot and select the Ventoy drive from the boot menu (F12/F11/Esc).
3. Select `mbl.efi` in the Ventoy file browser.
4. If a "Security Violation" error appears:
   - Ventoy includes a MokManager fallback.
   - Select **Enroll Key** or **Enroll Hash**.
   - Browse to `mbl.efi` and confirm.
   - Reboot.

## Method 2: Zero-Risk USB Script

Run the automated deployment script with the `-SecureBoot` flag:

```powershell
.\scripts\deploy_usb.ps1 -DriveLetter E -SecureBoot
```

This requires `shimx64.efi` and `mmx64.efi` in `tools/secure_boot/`. These binaries can be obtained from Fedora, Ubuntu, or another signed Linux distribution.

## Method 3: Internal ESP (Auto-Detection)

The internal deployment script auto-detects Secure Boot state and borrows a signed Shim from an existing Linux installation:

```powershell
.\scripts\deploy_internal.ps1
```

On first boot, MokManager will appear. Select **Enroll hash from disk**, browse to `EFI\MBL\grubx64.efi`, and confirm. Subsequent boots will not require enrollment.

## Method 4: Manual Hash Enrollment (No Extra Files)

1. Prepare the USB using `.\scripts\deploy_usb.ps1` (standard mode, no `-SecureBoot` flag).
2. Reboot and attempt to boot from the USB.
3. If the BIOS blocks execution, enter BIOS settings.
4. Navigate to **Secure Boot** > **Custom Mode** or **Key Management**.
5. Select **Enroll Hash from Disk**.
6. Browse to `EFI\BOOT\BOOTX64.EFI` on the USB and confirm.
7. Save and exit.

## Troubleshooting

| Symptom                                         | Cause                                          | Resolution                                 |
| ----------------------------------------------- | ---------------------------------------------- | ------------------------------------------ |
| MBL is skipped; Linux or Windows boots directly | Secure Boot is on and MBL is not trusted       | Enroll the MBL hash using Method 3 or 4    |
| "Access Denied" or "Security Violation"         | Secure Boot is blocking unsigned execution     | Enroll the hash via BIOS or MokManager     |
| MokManager does not appear                      | `mmx64.efi` is missing from the boot directory | Place `mmx64.efi` alongside `BOOTX64.EFI`  |
| "Invalid Image" error                           | Debug build metadata may be incompatible       | Rebuild with `cargo build --release`       |
| Internal deployment fails                       | Insufficient privileges                        | Run `deploy_internal.ps1` as Administrator |
