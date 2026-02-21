# ============================================================================
# MBL - USB Deployment Script
# ============================================================================
# Implements the "Zero-Risk" protocol for safe testing on real hardware.
# Deploys MBL to a removable FAT32 USB drive with optional Secure Boot
# support via Shim + MOK Manager.
# ============================================================================

param (
    [switch]$SecureBoot,
    [string]$DriveLetter
)

$ErrorActionPreference = "Stop"

$PROJECT_ROOT = (Resolve-Path "$PSScriptRoot\..").Path

Write-Host "`n---------------------------------------------------" -ForegroundColor Magenta
Write-Host "  MBL > ZERO-RISK USB DEPLOYMENT" -ForegroundColor Magenta
Write-Host "---------------------------------------------------`n" -ForegroundColor Magenta

# ---------------------------------------------------------------------------
# Step 1: Detect removable drives
# ---------------------------------------------------------------------------
if (-not $DriveLetter) {
    Write-Host "[1/4] Scanning for removable drives..." -ForegroundColor Cyan
    $drives = Get-Volume | Where-Object {
        $_.DriveType -eq 'Removable' -and $_.DriveLetter -ne $null
    }

    if (-not $drives) {
        Write-Error "No removable USB drives detected. Insert a FAT32 USB drive."
        exit 1
    }

    Write-Host "Available USB drives:" -ForegroundColor Yellow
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

Write-Host "Target: $targetDrive" -ForegroundColor Green

# ---------------------------------------------------------------------------
# Step 2: Build (Release)
# ---------------------------------------------------------------------------
Write-Host "`n[2/4] Building MBL (Release)..." -ForegroundColor Cyan
$CARGO_BIN = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
& $CARGO_BIN build --release --manifest-path "$PROJECT_ROOT\Cargo.toml"
if ($LASTEXITCODE -ne 0) { Write-Error "Build failed."; exit 1 }

# ---------------------------------------------------------------------------
# Step 3: Prepare USB structure
# ---------------------------------------------------------------------------
Write-Host "`n[3/4] Preparing USB structure..." -ForegroundColor Cyan
$BOOT_DIR = "$targetDrive\EFI\BOOT"
$CONFIG_DIR = "$targetDrive\EFI\MBL"

if (-not (Test-Path $BOOT_DIR)) { New-Item -ItemType Directory -Path $BOOT_DIR   -Force | Out-Null }
if (-not (Test-Path $CONFIG_DIR)) { New-Item -ItemType Directory -Path $CONFIG_DIR -Force | Out-Null }

$MBL_BIN = "$PROJECT_ROOT\target\x86_64-unknown-uefi\release\mbl.efi"

if ($SecureBoot) {
    Write-Host "  [!] Secure Boot mode (Shim + MOK Manager)" -ForegroundColor Yellow

    $SHIM_SRC = "$PROJECT_ROOT\tools\secure_boot\shimx64.efi"
    $MM_SRC = "$PROJECT_ROOT\tools\secure_boot\mmx64.efi"

    if (-not (Test-Path $SHIM_SRC)) {
        Write-Host "  [!] Shim binaries not found in 'tools\secure_boot\'." -ForegroundColor Red
        Write-Host "  Download 'shimx64.efi' and 'mmx64.efi' (e.g. from Fedora/Ubuntu) and place them there." -ForegroundColor Gray
        exit 1
    }

    Copy-Item $SHIM_SRC "$BOOT_DIR\BOOTX64.EFI" -Force
    Copy-Item $MM_SRC   "$BOOT_DIR\mmx64.efi"   -Force
    Copy-Item $MBL_BIN  "$BOOT_DIR\grubx64.efi"  -Force
}
else {
    Write-Host "  Standard mode: MBL as primary bootloader."
    Copy-Item $MBL_BIN "$BOOT_DIR\BOOTX64.EFI" -Force
}

# ---------------------------------------------------------------------------
# Step 4: Copy configuration
# ---------------------------------------------------------------------------
if (Test-Path "$PROJECT_ROOT\EFI\MBL\config.json") {
    Copy-Item "$PROJECT_ROOT\EFI\MBL\config.json" "$CONFIG_DIR\config.json" -Force
}
elseif (Test-Path "$PROJECT_ROOT\target\esp\EFI\MBL\config.json") {
    Copy-Item "$PROJECT_ROOT\target\esp\EFI\MBL\config.json" "$CONFIG_DIR\config.json" -Force
}

# ---------------------------------------------------------------------------
# Summary
# ---------------------------------------------------------------------------
Write-Host "`n---------------------------------------------------" -ForegroundColor Magenta
Write-Host "  MBL deployed to $targetDrive" -ForegroundColor Green
Write-Host "---------------------------------------------------`n" -ForegroundColor Magenta

Write-Host "NEXT STEPS:" -ForegroundColor Yellow
Write-Host "  1. Safely eject the USB drive."
Write-Host "  2. Restart the PC."
Write-Host "  3. Press F12 (or Boot Menu key) during startup."
Write-Host "  4. Select 'UEFI: [USB Drive]'."
if ($SecureBoot) {
    Write-Host "  5. If prompted, select 'Enroll Hash', browse to EFI\BOOT\grubx64.efi, and confirm."
}
