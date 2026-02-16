# Research: Secure Boot & USB Deployment

## Goal

Enable MBL to boot on real hardware with Secure Boot ON, using a "Zero-Risk" (non-destructive) USB method.

## Secure Boot Options

### 1. Disable Secure Boot

- **Pros:** Easiest, works instantly.
- **Cons:** Reduces system security, annoying to toggle.

### 2. Shim + MOK (Machine Owner Key)

- **Mechanism:** Use a signed `shimx64.efi` (trusted by BIOS) to load an unsigned loader. When successful, Shim detects the unsigned loader and prompts to enroll its hash or Certificate via `mmx64.efi`.
- **Implementation:**
  1. Download `shimx64.efi` and `mmx64.efi`.
  2. Structure USB as:
     - `/EFI/BOOT/BOOTX64.EFI` (the signed Shim)
     - `/EFI/BOOT/grubx64.efi` (our `mbl.efi`)
     - `/EFI/BOOT/mmx64.efi` (MOK Manager)
  3. User enrolls hash on first boot.

### 3. Self-Signing

- **Mechanism:** Sign `mbl.efi` with a private key and add the public certificate to the BIOS DB.
- **Problem:** Writing to BIOS variables from Windows is difficult/unreliable; usually requires physical BIOS menu navigation.

## Zero-Risk USB Protocol

Based on the provided image:

1. Format USB to FAT32.
2. Create `EFI\BOOT` directory.
3. Build MBL in **Release** mode (`--release`).
4. Copy `target/x86_64-unknown-uefi/release/mbl.efi` to `USB:\EFI\BOOT\BOOTX64.EFI`.
5. Reboot and select USB.

## Ventoy Integration

Ventoy supports Secure Boot via its own custom certificate enrollment. If MBL is placed on a Ventoy drive, it will boot if MBL itself is signed or if Ventoy's bypass is active.

## Recommendations

- Use the **Shim + MOK** structure for the deployment script to maximize compatibility with Secure Boot "out of the box" (with one-time hash enrollment).
- Create a PowerShell script `deploy_usb.ps1` that automates the file copying and structure creation.
