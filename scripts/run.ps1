# ============================================================================
# MBL - Build & Run Script (Debug)
# ============================================================================
# Builds the UEFI application in debug mode and launches it in QEMU with
# nographic serial output for rapid iteration.
# ============================================================================

$ErrorActionPreference = "Stop"

# ---------------------------------------------------------------------------
# Paths
# ---------------------------------------------------------------------------
$PROJECT_ROOT = (Resolve-Path "$PSScriptRoot\..").Path
$CARGO_BIN = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
$QEMU_BIN = "C:\Program Files\qemu\qemu-system-x86_64.exe"
$OVMF_PATH = "$PROJECT_ROOT\ovmf\OVMF.fd"
$ESP_DIR = "$PROJECT_ROOT\target\esp"
$EFI_BIN = "$PROJECT_ROOT\target\x86_64-unknown-uefi\debug\mbl.efi"

# ---------------------------------------------------------------------------
# Validation
# ---------------------------------------------------------------------------
function Test-Dependencies {
    if (-not (Test-Path $CARGO_BIN)) { throw "Cargo not found at $CARGO_BIN" }
    if (-not (Test-Path $QEMU_BIN)) { throw "QEMU not found at $QEMU_BIN" }
    if (-not (Test-Path $OVMF_PATH)) { throw "OVMF firmware not found at $OVMF_PATH" }
}

# ---------------------------------------------------------------------------
# Step 1: Build (Debug)
# ---------------------------------------------------------------------------
Write-Host "`n[1/3] Building MBL (Debug)..." -ForegroundColor Cyan
Test-Dependencies
& $CARGO_BIN build --manifest-path "$PROJECT_ROOT\Cargo.toml"
if ($LASTEXITCODE -ne 0) {
    Write-Error "Cargo build failed with exit code $LASTEXITCODE"
    exit 1
}

# ---------------------------------------------------------------------------
# Step 2: Prepare ESP
# ---------------------------------------------------------------------------
Write-Host "[2/3] Preparing EFI System Partition (ESP)..." -ForegroundColor Cyan
$BOOT_DIR = "$ESP_DIR\EFI\BOOT"
if (-not (Test-Path $BOOT_DIR)) {
    New-Item -ItemType Directory -Path $BOOT_DIR -Force | Out-Null
}
Copy-Item $EFI_BIN "$BOOT_DIR\BOOTX64.EFI" -Force

# ---------------------------------------------------------------------------
# Step 3: Launch QEMU (nographic serial)
# ---------------------------------------------------------------------------
Write-Host "[3/3] Launching QEMU (nographic serial mode)..." -ForegroundColor Cyan
Write-Host "Monitoring output in terminal...`n" -ForegroundColor Yellow

& $QEMU_BIN -bios $OVMF_PATH `
    -drive "format=raw,file=fat:rw:$ESP_DIR" `
    -net none `
    -nographic `
    -serial stdio `
    -debugcon file:uefi_debug.log `
    -global isa-debugcon.iobase=0x402
