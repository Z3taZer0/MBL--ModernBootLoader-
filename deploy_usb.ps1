# Modern Boot Loader (MBL) - USB Deployment Script
# Implements the "Zero-Risk" Protocol for safe testing on real hardware.

param (
    [switch]$SecureBoot,
    [string]$DriveLetter
)

$ErrorActionPreference = "Stop"

Write-Host "`n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Magenta
Write-Host "  MBL ► ZERO-RISK USB DEPLOYMENT" -ForegroundColor Magenta
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━`n" -ForegroundColor Magenta

# 1. Detect Removable Drives
if (-not $DriveLetter) {
    Write-Host "[1/4] Scanning for removable drives..." -ForegroundColor Cyan
    $drives = Get-Volume | Where-Object { $_.DriveType -eq 'Removable' -and $_.DriveLetter -ne $null }
    
    if (-not $drives) {
        Write-Error "No removable USB drives detected. Please insert a FAT32 USB drive."
        exit 1
    }

    Write-Host "Available USB Drives:" -ForegroundColor Yellow
    for ($i = 0; $i -lt $drives.Count; $i++) {
        $d = $drives[$i]
        Write-Host "  [$i] $($d.DriveLetter): ($($d.FileSystemLabel)) - $($d.Size/1GB -as [int])GB"
    }

    $selection = Read-Host "`nSelect drive index [0-$($drives.Count - 1)]"
    $targetDrive = $drives[$selection].DriveLetter + ":"
}
else {
    $targetDrive = $DriveLetter
    if ($targetDrive -notmatch ":$") { $targetDrive += ":" }
}

Write-Host "Target Drive: $targetDrive" -ForegroundColor Green

# 2. Build MBL (Release)
Write-Host "`n[2/4] Building MBL in Release mode..." -ForegroundColor Cyan
$CARGO_BIN = "C:\Users\lilian\.cargo\bin\cargo.exe"
& $CARGO_BIN build --release
if ($LASTEXITCODE -ne 0) { Write-Error "Build failed."; exit 1 }

# 3. Prepare USB Structure
Write-Host "`n[3/4] Preparing USB structure..." -ForegroundColor Cyan
$BOOT_DIR = "$targetDrive\EFI\BOOT"
$CONFIG_DIR = "$targetDrive\EFI\MBL"

if (-not (Test-Path $BOOT_DIR)) { New-Item -ItemType Directory -Path $BOOT_DIR -Force | Out-Null }
if (-not (Test-Path $CONFIG_DIR)) { New-Item -ItemType Directory -Path $CONFIG_DIR -Force | Out-Null }

$MBL_BIN = "target/x86_64-unknown-uefi/release/mbl.efi"

if ($SecureBoot) {
    Write-Host "  [!] Secure Boot mode enabled (Shim + MOK Manager)" -ForegroundColor Yellow
    
    # Check for Shim tools
    $SHIM_SRC = "tools\secure_boot\shimx64.efi"
    $MM_SRC = "tools\secure_boot\mmx64.efi"
    
    if (-not (Test-Path $SHIM_SRC)) {
        Write-Host "  [!] Shim binaries not found in 'tools\secure_boot\'." -ForegroundColor Red
        Write-Host "  Please download 'shimx64.efi' and 'mmx64.efi' (e.g. from Fedora/Ubuntu) and place them there." -ForegroundColor Gray
        exit 1
    }
    
    Copy-Item $SHIM_SRC "$BOOT_DIR\BOOTX64.EFI" -Force
    Copy-Item $MM_SRC "$BOOT_DIR\mmx64.efi" -Force
    Copy-Item $MBL_BIN "$BOOT_DIR\grubx64.efi" -Force # Shim looks for grubx64.efi by default
}
else {
    Write-Host "  Standard mode: MBL as primary bootloader."
    Copy-Item $MBL_BIN "$BOOT_DIR\BOOTX64.EFI" -Force
}

# 4. Copy Config
if (Test-Path "EFI\MBL\config.json") {
    Copy-Item "EFI\MBL\config.json" "$CONFIG_DIR\config.json" -Force
}
elseif (Test-Path "target\esp\EFI\MBL\config.json") {
    Copy-Item "target\esp\EFI\MBL\config.json" "$CONFIG_DIR\config.json" -Force
}

Write-Host "`n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Magenta
Write-Host "  SUCCESS: MBL Deployed to $targetDrive" -ForegroundColor Green
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━`n" -ForegroundColor Magenta

Write-Host "NEXT STEPS:" -ForegroundColor Yellow
Write-Host "1. Safely eject the USB drive."
Write-Host "2. Restart your PC."
Write-Host "3. Press F12 (or your Boot Menu key) during startup."
Write-Host "4. Select 'UEFI: [Your USB Name]'"
if ($SecureBoot) {
    Write-Host "5. Secure Boot may prompt you to 'Enroll Hash' or 'Enroll Key'."
    Write-Host "   Select 'Enroll Hash', browse to EFI\BOOT\grubx64.efi, and confirm."
}
Write-Host "`nEnjoy MBL!" -ForegroundColor Cyan
