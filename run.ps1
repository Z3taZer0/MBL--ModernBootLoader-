# Modern Boot Loader (MBL) - Build & Run Script
# Facilitates building the UEFI application and launching it in QEMU.

# --- Configuration ---
$CARGO_BIN = "C:\Users\lilian\.cargo\bin\cargo.exe"
$QEMU_BIN = "C:\Program Files\qemu\qemu-system-x86_64.exe"
$OVMF_PATH = "ovmf/OVMF.fd"
$ESP_DIR = "target/esp"
$EFI_BIN = "target/x86_64-unknown-uefi/debug/mbl.efi"

# --- Validation ---
function Test-Dependencies {
    if (-not (Test-Path $CARGO_BIN)) { throw "Cargo not found at $CARGO_BIN" }
    if (-not (Test-Path $QEMU_BIN)) { throw "QEMU not found at $QEMU_BIN" }
    if (-not (Test-Path $OVMF_PATH)) { throw "OVMF firmware not found at $OVMF_PATH" }
}

# --- Step 1: Build ---
Write-Host "`n[1/3] Building MBL..." -ForegroundColor Cyan
Test-Dependencies
& $CARGO_BIN build
if ($LASTEXITCODE -ne 0) {
    Write-Error "Cargo build failed with exit code $LASTEXITCODE"
    exit 1
}

# --- Step 2: Deployment ---
Write-Host "[2/3] Preparing EFI System Partition (ESP)..." -ForegroundColor Cyan
$BOOT_DIR = "$ESP_DIR/EFI/BOOT"
if (-not (Test-Path $BOOT_DIR)) { 
    New-Item -ItemType Directory -Path $BOOT_DIR -Force | Out-Null 
}

# Standard UEFI boot filename for x64
Copy-Item $EFI_BIN "$BOOT_DIR/BOOTX64.EFI" -Force

# --- Step 3: Execution ---
Write-Host "[3/3] Launching QEMU (Headless Serial Mode)..." -ForegroundColor Cyan
Write-Host "Monitoring output in terminal...`n" -ForegroundColor Yellow

& $QEMU_BIN -bios $OVMF_PATH `
    -drive "format=raw,file=fat:rw:$ESP_DIR" `
    -net none `
    -nographic `
    -serial stdio `
    -debugcon file:uefi_debug.log `
    -global isa-debugcon.iobase=0x402
