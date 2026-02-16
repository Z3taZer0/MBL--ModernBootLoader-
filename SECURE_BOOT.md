# Secure Boot Guide for MBL

To make MBL work on a PC with **Secure Boot ENABLED**, follow these instructions.

## Method 1: The "Ventoy" Way (Easiest)

If you are using a **Ventoy** USB drive:

1. Copy `target/x86_64-unknown-uefi/release/mbl.efi` to your Ventoy partition.
2. Reboot and select the Ventoy drive from your Boot Menu (F12/F11/Esc).
3. Select `mbl.efi` in the Ventoy menu.
4. **If it fails with "Security Violation":**
   - Ventoy usually comes with a `MokManager` fallback.
   - When prompted, select **Enroll Key / Enroll Hash**.
   - Browse to where you put `mbl.efi` and select it.
   - Confirm and reboot.

## Method 2: The "Zero-Risk" Script (Most Compatible)

Run the automated script to prepare a dedicated USB:

```powershell
./deploy_usb.ps1 -SecureBoot
```

_Note: This requires `shimx64.efi` in the `tools/secure_boot` folder._

## Method 3: Manual Hash Enrollment (No extra files)

If you just want to use a regular USB without Shim:

1. Prepare the USB using `./deploy_usb.ps1` (Standard mode).
2. Reboot and boot from the USB.
3. If the BIOS blocks it, go into your BIOS settings.
4. Look for **Secure Boot -> Enforce / Custom Mode**.
5. Select **Enroll Hash from Disk**.
6. Navigate to `EFI\BOOT\BOOTX64.EFI` on the USB drive.
7. Save and Exit.

## Troubleshooting

- **"Access Denied":** This confirms Secure Boot is doing its job. You MUST enroll the hash of the binary so your BIOS trusts MBL.
- **"Invalid Image":** Ensure you built the binary with `cargo build --release`. Debug builds sometimes have metadata that BIOS doesn't like.
