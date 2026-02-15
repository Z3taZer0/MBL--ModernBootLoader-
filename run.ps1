# MBL Build & Run Script (Final Phase 1)

$CARGO = "C:\Users\lilian\.cargo\bin\cargo.exe"
$QEMU = "C:\Program Files\qemu\qemu-system-x86_64.exe"
$OVMF = "ovmf/OVMF.fd"

# 1. Build
Write-Host "--- Building MBL ---" -ForegroundColor Cyan
& $CARGO build
if ($LASTEXITCODE -ne 0) {
    Write-Error "Build failed!"
    exit 1
}

# 2. Deployment
$ESP = "target/esp"
if (-not (Test-Path "$ESP/EFI/BOOT")) { New-Item -ItemType Directory -Path "$ESP/EFI/BOOT" -Force }
Copy-Item "target/x86_64-unknown-uefi/debug/mbl.efi" "$ESP/EFI/BOOT/BOOTX64.EFI" -Force

# 3. Run in QEMU (Headless/Agent Mode)
Write-Host "--- Launching QEMU ---" -ForegroundColor Cyan
Write-Host "NOTE: All output is being captured in the terminal." -ForegroundColor Yellow

# Use -display none and -serial stdio to make it agent-readable
# We also use -device sga to show the BIOS output if needed, but not necessary for EFI
& $QEMU -bios $OVMF `
    -drive "format=raw,file=fat:rw:$ESP" `
    -net none `
    -nographic `
    -serial stdio `
    -debugcon file:uefi_debug.log `
    -global isa-debugcon.iobase=0x402
