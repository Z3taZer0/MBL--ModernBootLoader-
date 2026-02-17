# MBL - Graphical Test Suite
# ---------------------------
# This script automates the build process, prepares a localized EFI System Partition (ESP),
# and launches a virtualized QEMU environment for UI and functionality verification.

$CARGO_BIN = "C:\Users\lilian\.cargo\bin\cargo.exe"
$QEMU_BIN = "C:\Program Files\qemu\qemu-system-x86_64.exe"
$OVMF_PATH = "ovmf/OVMF.fd"
$ESP_ROOT = "target/esp"

# Binary sources
$TARGET_RELEASE = "target/x86_64-unknown-uefi/release/mbl.efi"

Write-Host "`n[1/3] Building MBL Kernel (Release mode)..." -ForegroundColor Cyan
& $CARGO_BIN build --release
if ($LASTEXITCODE -ne 0) { 
    Write-Host "Build failed. Extraction aborted." -ForegroundColor Red
    exit 1 
}

Write-Host "[2/3] Orchestrating EFI System Partition (ESP)..." -ForegroundColor Cyan

# Define standard UEFI paths
$BOOT_DIR = "$ESP_ROOT/EFI/BOOT"
$CONFIG_DIR = "$ESP_ROOT/EFI/MBL"
$WIN_DIR = "$ESP_ROOT/EFI/Microsoft/Boot"
$GARUDA_DIR = "$ESP_ROOT/EFI/Garuda"

# Ensure directories exist
$PATHS = @($BOOT_DIR, $CONFIG_DIR, $WIN_DIR, $GARUDA_DIR)
foreach ($P in $PATHS) {
    if (-not (Test-Path $P)) { New-Item -ItemType Directory -Path $P -Force | Out-Null }
}

# 1. Install MBL as the primary bootloader
Copy-Item $TARGET_RELEASE "$BOOT_DIR/BOOTX64.EFI" -Force

# 2. Simulate external operating systems for Discovery testing
# We use MBL's own binary as a "dummy" for Windows/Linux loaders
Copy-Item $TARGET_RELEASE "$WIN_DIR/bootmgfw.efi" -Force
Copy-Item $TARGET_RELEASE "$GARUDA_DIR/grubx64.efi" -Force

# 3. Synchronize sample configuration
$SAMPLE_CONFIG = @{
    timeout        = 10
    default_entry  = "Windows Boot Manager"
    custom_entries = @()
} | ConvertTo-Json
Set-Content -Path "$CONFIG_DIR/config.json" -Value $SAMPLE_CONFIG

Write-Host "[3/3] Initializing QEMU Runtime Environment..." -ForegroundColor Cyan
Write-Host "Select Resolution for Scaling Test:" -ForegroundColor Cyan
Write-Host "1) 1080p (Standard)"
Write-Host "2) 4K (DPI High-Scaling Test)"
$res_choice = Read-Host "Choice (1 or 2)"

$XRES = 1920
$YRES = 1080

if ($res_choice -eq '2') {
    $XRES = 3840
    $YRES = 2160
    Write-Host "Simulating 4K High-DPI Environment..." -ForegroundColor Green
}

Write-Host "Testing hardware compatibility and UI rendering...`n" -ForegroundColor Yellow

# Launch QEMU with VirtIO VGA and serial output enabled
& $QEMU_BIN -bios $OVMF_PATH `
    -drive "format=raw,file=fat:rw:$ESP_ROOT" `
    -m 1024M `
    -device "virtio-vga,xres=$XRES,yres=$YRES" `
    -serial stdio `
    -name "Modern Boot Loader (MBL) Verified Environment"

# Execution Handover / Deployment
Write-Host "`nEmulator session closed. Synchronize to external PSSD (D:)? (y/n)" -ForegroundColor Cyan
$choice = Read-Host
if ($choice -eq 'y') {
    Write-Host "Propagating binaries to Samsung PSSD..." -ForegroundColor Green
    Copy-Item $TARGET_RELEASE "D:\mbl.efi" -Force
    Write-Host "Deployment successful. Hardware is ready for testing." -ForegroundColor Green
}
