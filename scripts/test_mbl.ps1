# ============================================================================
# MBL - Integration Test Suite
# ============================================================================
# Automates the build process, prepares a localized EFI System Partition (ESP),
# and launches a virtualized QEMU environment for UI and functionality testing.
# ============================================================================

$ErrorActionPreference = "Stop"

# ---------------------------------------------------------------------------
# Paths
# ---------------------------------------------------------------------------
$PROJECT_ROOT  = (Resolve-Path "$PSScriptRoot\..").Path
$CARGO_BIN     = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
$QEMU_BIN      = "C:\Program Files\qemu\qemu-system-x86_64.exe"
$OVMF_PATH     = "$PROJECT_ROOT\ovmf\OVMF.fd"
$ESP_ROOT      = "$PROJECT_ROOT\target\esp"
$TARGET_BINARY = "$PROJECT_ROOT\target\x86_64-unknown-uefi\release\mbl.efi"

# ---------------------------------------------------------------------------
# Step 1: Build (Release)
# ---------------------------------------------------------------------------
Write-Host "`n[1/3] Building MBL Kernel (Release mode)..." -ForegroundColor Cyan
& $CARGO_BIN build --release --manifest-path "$PROJECT_ROOT\Cargo.toml"
if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed. Aborting." -ForegroundColor Red
    exit 1
}

# ---------------------------------------------------------------------------
# Step 2: Prepare ESP
# ---------------------------------------------------------------------------
Write-Host "[2/3] Orchestrating EFI System Partition (ESP)..." -ForegroundColor Cyan

$BOOT_DIR   = "$ESP_ROOT\EFI\BOOT"
$CONFIG_DIR = "$ESP_ROOT\EFI\MBL"
$WIN_DIR    = "$ESP_ROOT\EFI\Microsoft\Boot"
$GARUDA_DIR = "$ESP_ROOT\EFI\Garuda"

foreach ($dir in @($BOOT_DIR, $CONFIG_DIR, $WIN_DIR, $GARUDA_DIR)) {
    if (-not (Test-Path $dir)) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
    }
}

# Install MBL as the primary bootloader
Copy-Item $TARGET_BINARY "$BOOT_DIR\BOOTX64.EFI" -Force

# Simulate external OS loaders for discovery testing
Copy-Item $TARGET_BINARY "$WIN_DIR\bootmgfw.efi"   -Force
Copy-Item $TARGET_BINARY "$GARUDA_DIR\grubx64.efi" -Force

# Write sample configuration
$SAMPLE_CONFIG = @{
    timeout        = 10
    default_entry  = "Windows Boot Manager"
    custom_entries = @()
} | ConvertTo-Json
Set-Content -Path "$CONFIG_DIR\config.json" -Value $SAMPLE_CONFIG

# ---------------------------------------------------------------------------
# Step 3: Launch QEMU
# ---------------------------------------------------------------------------
Write-Host "[3/3] Initializing QEMU Runtime Environment..." -ForegroundColor Cyan

Write-Host "Select resolution for scaling test:" -ForegroundColor Cyan
Write-Host "  1) 1920x1080 (Standard)"
Write-Host "  2) 3840x2160 (4K High-DPI)"
$res_choice = Read-Host "Choice (1 or 2)"

$XRES = 1920
$YRES = 1080

if ($res_choice -eq '2') {
    $XRES = 3840
    $YRES = 2160
    Write-Host "Simulating 4K High-DPI environment..." -ForegroundColor Green
}

Write-Host "Launching emulator...`n" -ForegroundColor Yellow

& $QEMU_BIN -bios $OVMF_PATH `
    -drive "format=raw,file=fat:rw:$ESP_ROOT" `
    -m 1024M `
    -device "virtio-vga,xres=$XRES,yres=$YRES" `
    -serial stdio `
    -name "Modern Boot Loader (MBL) - Test Environment"

# ---------------------------------------------------------------------------
# Post-run: optional USB sync
# ---------------------------------------------------------------------------
Write-Host "`nEmulator session closed. Synchronize to external PSSD (D:)? (y/n)" -ForegroundColor Cyan
$choice = Read-Host
if ($choice -eq 'y') {
    Write-Host "Propagating binary to Samsung PSSD..." -ForegroundColor Green
    Copy-Item $TARGET_BINARY "D:\mbl.efi" -Force
    Write-Host "Deployment complete." -ForegroundColor Green
}
