# Modern Boot Loader - Deployment Script
# ------------------------------------
# This script performs the following:
# 1. Mounts the Hidden EFI System Partition (ESP).
# 2. Deploys mbl.efi and config.json to the internal drive.
# 3. Registers MBL as the priority bootloader in your UEFI Firmware menu.
# 
# REQUIREMENT: Must be run as Administrator.

if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host "ERROR: This script must be run as Administrator." -ForegroundColor Red
    Write-Host "Right-click your terminal (PowerShell) and select 'Run as Administrator'."
    exit
}

$target_bin = "target\x86_64-unknown-uefi\release\mbl.efi"
if (-not (Test-Path $target_bin)) {
    Write-Host "Binary not found. Building now..." -ForegroundColor Yellow
    cargo build --release
}

# User suggested Z:, let's prioritize it
$ESP_DRIVE = "Z:"

# 1. Mount or Detect the ESP
Write-Host "`n[1/4] Accessing EFI System Partition..." -ForegroundColor Cyan

if (Test-Path "$ESP_DRIVE\EFI") {
    Write-Host "ESP already mounted at $ESP_DRIVE." -ForegroundColor Green
}
else {
    Write-Host "Attempting to mount ESP to $ESP_DRIVE..." -ForegroundColor Gray
    # Try mounting. If Z: is occupied or incorrect, it might fail.
    mountvol $ESP_DRIVE /S
    Start-Sleep -Seconds 1
    
    if (-not (Test-Path "$ESP_DRIVE\EFI")) {
        Write-Host "ERROR: Could not access ESP at $ESP_DRIVE." -ForegroundColor Red
        Write-Host "If your ESP is on a different letter, please update the script."
        exit
    }
}

# 2. Create MBL Directory Structure
Write-Host "[2/4] Preparing MBL Directories..." -ForegroundColor Cyan
$MBL_ROOT = "$ESP_DRIVE\EFI\MBL"
if (-not (Test-Path $MBL_ROOT)) {
    New-Item -ItemType Directory -Path $MBL_ROOT -Force | Out-Null
}

# 3. Deploy Binaries & Config
Write-Host "[3/4] Copying System Files..." -ForegroundColor Cyan
Copy-Item $target_bin "$MBL_ROOT\mbl.efi" -Force

$config_content = @{
    timeout        = 10
    custom_entries = @()
} | ConvertTo-Json
Set-Content -Path "$MBL_ROOT\config.json" -Value $config_content

# 4. Inject into UEFI Boot Manager
Write-Host "[4/4] Registering in Firmware NVRAM..." -ForegroundColor Cyan
$bcd_raw = bcdedit /copy "{bootmgr}" /d "Modern Boot Loader"
if ($bcd_raw -match "{([a-fA-F0-9-]+)}") {
    $guid = "{$($matches[1])}"
    
    # Configure the entry
    bcdedit /set $guid path \EFI\MBL\mbl.efi
    
    # Set as priority #1
    bcdedit /set "{fwbootmgr}" displayorder $guid /addfirst
    
    Write-Host "`nSUCCESS! MBL has been installed and set as the default loader." -ForegroundColor Green
    Write-Host "Boot Entry ID: $guid" -ForegroundColor Gray
}
else {
    Write-Host "Manual Step Required: Could not automatically create the BCD entry." -ForegroundColor Yellow
    Write-Host "Run: bcdedit /set {bootmgr} path \EFI\MBL\mbl.efi  (If you wish to replace Windows Boot Manager)"
}

Write-Host "`nDone. If you want to unmount $ESP_DRIVE later, run: mountvol $ESP_DRIVE /D" -ForegroundColor Gray
Write-Host "You can now restart your PC and enjoy MBL!" -ForegroundColor Cyan
