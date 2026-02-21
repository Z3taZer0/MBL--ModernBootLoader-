# Secure Boot Guide

This document describes methods for running MBL on systems with Secure Boot enabled.

MBL is an unsigned EFI binary. To run it with Secure Boot, its identity must be registered with the firmware or with Shim's Machine Owner Key (MOK) system. The deploy script handles the Shim chain setup automatically, but **one-time enrollment** is required.

## Automated Enrollment (Recommended)

This is the most reliable method. It uses `mokutil` from Linux to pre-stage the enrollment, so MokManager only needs password confirmation.

### Step 1: Deploy from Windows

Run the internal deployment script from an Administrator PowerShell:

```powershell
.\scripts\deploy_internal.ps1
```

The script auto-detects Secure Boot and deploys the Shim chain (`shimx64.efi` → `grubx64.efi`).

### Step 2: Enroll from Linux

Boot into your Linux installation (select it from the BIOS boot menu or let MBL fall through). Then run:

```bash
# Install required packages (Garuda/Arch)
sudo pacman -S mokutil sbsigntools openssl

# Run the enrollment script
sudo bash /path/to/MBL/scripts/enroll_secureboot.sh
```

The script has two modes:

| Mode           | Command                | Security | Description                                                  |
| -------------- | ---------------------- | -------- | ------------------------------------------------------------ |
| Sign (default) | `--sign`               | Full     | Self-signs MBL and imports the signing certificate into MOK. |
| Quick bypass   | `--disable-validation` | Reduced  | Disables Shim's binary validation entirely.                  |

You will be prompted to create a one-time password. Remember it.

### Step 3: Confirm in MokManager

1. Reboot your PC.
2. MokManager (blue screen) appears automatically.
3. Select **Enroll MOK** (if using `--sign`) or **Change Secure Boot state** (if using `--disable-validation`).
4. Enter the password **character by character** using the on-screen keyboard.
5. Confirm and reboot.

MBL will boot directly on all future starts.

## Manual MokManager Enrollment

If you cannot boot into Linux, you can enroll the hash manually through MokManager:

1. Reboot. MokManager (blue screen) will appear.
2. Select **Enroll hash from disk**.
3. Navigate: **EFI** → **MBL** → **grubx64.efi**.
4. Select the file and confirm with **Yes**.
5. Select **Continue boot**.
6. On next reboot, MBL will start normally.

## BIOS Hash Enrollment

If your firmware supports direct hash enrollment:

1. Enter BIOS settings (F2/Del during POST).
2. Navigate to **Secure Boot** → **Key Management** or **Authorized Signatures**.
3. Select **Enroll Hash from Disk**.
4. Browse to the ESP: **EFI\MBL\mbl.efi** (or **grubx64.efi** if deployed via Shim).
5. Confirm enrollment and save settings.

This enrolls the hash directly in the firmware `db`, bypassing Shim entirely.

## Ventoy USB

If testing with a Ventoy-prepared USB drive:

1. Copy `target/x86_64-unknown-uefi/release/mbl.efi` to the Ventoy data partition.
2. Reboot and select the Ventoy drive from the boot menu.
3. Select `mbl.efi` in the Ventoy file browser.
4. If a "Security Violation" error appears, select **Enroll Key/Hash** and confirm.

## Troubleshooting

| Symptom                                                       | Cause                                    | Resolution                                                             |
| ------------------------------------------------------------- | ---------------------------------------- | ---------------------------------------------------------------------- |
| "Security Policy Violation" flashes briefly, then Linux boots | MBL hash not enrolled in MOK             | Run `enroll_secureboot.sh` from Linux (see Automated Enrollment above) |
| MokManager appears but enrollment fails                       | No pre-staged enrollment request         | Run `enroll_secureboot.sh --sign` to pre-stage with `mokutil`          |
| MBL is skipped entirely; Linux boots directly                 | Secure Boot is on and MBL is not trusted | Use any enrollment method above                                        |
| MokManager keyboard doesn't work                              | Firmware USB driver issue                | Try PS/2 keyboard, or use BIOS enrollment instead                      |
| "Invalid Image" error                                         | Debug build metadata may be incompatible | Rebuild with `cargo build --release`                                   |
| Internal deployment fails                                     | Insufficient privileges                  | Run `deploy_internal.ps1` as Administrator                             |
| `mokutil` command not found                                   | Package not installed                    | `sudo pacman -S mokutil` (Arch/Garuda)                                 |
| `sbsign` command not found                                    | Package not installed                    | `sudo pacman -S sbsigntools` (Arch/Garuda)                             |
