# ============================================================================
# MBL - Internal Deployment Script
# ============================================================================
# 1. Mounts the hidden EFI System Partition (ESP).
# 2. Removes any previous MBL BCD entries (prevents duplicates).
# 3. Deploys mbl.efi and config.json to the internal drive.
# 4. Auto-detects Secure Boot and uses the Shim chain if active.
# 5. Registers MBL as the priority bootloader in UEFI NVRAM.
#
# SECURE BOOT: After deploying with Secure Boot active, boot into your
# Linux installation and run: ./scripts/enroll_secureboot.sh
# This pre-stages the MOK enrollment so MokManager only needs a password.
#
# REQUIREMENT: Must be run as Administrator.
# ============================================================================

param (
    [switch]$SecureBoot,
    [switch]$ForceNoSecureBoot
)

$ErrorActionPreference = "Stop"

$PROJECT_ROOT = (Resolve-Path "$PSScriptRoot\..").Path

# ---------------------------------------------------------------------------
# Administrator check
# ---------------------------------------------------------------------------
$is_admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)
if (-not $is_admin) {
    Write-Host "ERROR: This script must be run as Administrator." -ForegroundColor Red
    Write-Host "Right-click PowerShell and select 'Run as Administrator'."
    exit 1
}

# ---------------------------------------------------------------------------
# Auto-detect Secure Boot state
# ---------------------------------------------------------------------------
$secure_boot_active = $false
try {
    $secure_boot_active = Confirm-SecureBootUEFI
}
catch {
    $secure_boot_active = $false
}

# Determine whether to use the Shim chain:
#   -SecureBoot flag forces it on
#   -ForceNoSecureBoot flag forces it off (even if SB is detected)
#   Otherwise, auto-detect
$use_shim = $false
if ($ForceNoSecureBoot) {
    $use_shim = $false
    Write-Host "[i] Secure Boot shim disabled by -ForceNoSecureBoot flag." -ForegroundColor Gray
}
elseif ($SecureBoot) {
    $use_shim = $true
    Write-Host "[i] Secure Boot shim forced by -SecureBoot flag." -ForegroundColor Yellow
}
elseif ($secure_boot_active) {
    $use_shim = $true
    Write-Host "[i] Secure Boot DETECTED. Automatically enabling Shim chain." -ForegroundColor Yellow
}
else {
    Write-Host "[i] Secure Boot is OFF. Using standard deployment." -ForegroundColor Gray
}

# ---------------------------------------------------------------------------
# Build (if binary is missing)
# ---------------------------------------------------------------------------
$CARGO_BIN = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
$TARGET_BIN = "$PROJECT_ROOT\target\x86_64-unknown-uefi\release\mbl.efi"

if (-not (Test-Path $TARGET_BIN)) {
    Write-Host "Binary not found. Building in Release mode..." -ForegroundColor Yellow
    & $CARGO_BIN build --release --manifest-path "$PROJECT_ROOT\Cargo.toml"
    if ($LASTEXITCODE -ne 0) { Write-Error "Build failed."; exit 1 }
}

# ---------------------------------------------------------------------------
# Step 1: Mount or detect ESP
# ---------------------------------------------------------------------------
$ESP_DRIVE = "Z:"

Write-Host "`n[1/5] Accessing EFI System Partition..." -ForegroundColor Cyan

if (Test-Path "$ESP_DRIVE\EFI") {
    Write-Host "  ESP already mounted at $ESP_DRIVE." -ForegroundColor Green
}
else {
    Write-Host "  Attempting to mount ESP to $ESP_DRIVE..." -ForegroundColor Gray
    mountvol $ESP_DRIVE /S
    Start-Sleep -Seconds 1

    if (-not (Test-Path "$ESP_DRIVE\EFI")) {
        Write-Host "  ERROR: Could not access ESP at $ESP_DRIVE." -ForegroundColor Red
        Write-Host "  Update the `$ESP_DRIVE variable if your ESP uses a different letter."
        exit 1
    }
}

# ---------------------------------------------------------------------------
# Step 2: Remove ALL previous MBL BCD entries
# ---------------------------------------------------------------------------
Write-Host "[2/5] Cleaning up stale boot entries..." -ForegroundColor Cyan

# Parse bcdedit /enum firmware to find every "Modern Boot Loader" entry
$bcd_lines = bcdedit /enum firmware 2>$null
$current_identifier = $null
$mbl_guids = @()

foreach ($line in $bcd_lines) {
    if ($line -match '^\s*identifier\s+(\{[a-fA-F0-9-]+\})') {
        $current_identifier = $matches[1]
    }
    if ($line -match '^\s*description\s+Modern Boot Loader' -and $current_identifier) {
        $mbl_guids += $current_identifier
        $current_identifier = $null
    }
}

if ($mbl_guids.Count -gt 0) {
    Write-Host "  Found $($mbl_guids.Count) existing MBL entry/entries. Removing..." -ForegroundColor Yellow
    foreach ($guid in $mbl_guids) {
        bcdedit /delete $guid 2>$null | Out-Null
        Write-Host "    Deleted: $guid" -ForegroundColor Gray
    }
}
else {
    Write-Host "  No existing MBL entries found." -ForegroundColor Gray
}

# ---------------------------------------------------------------------------
# Step 3: Create MBL directory structure
# ---------------------------------------------------------------------------
Write-Host "[3/5] Preparing MBL directories..." -ForegroundColor Cyan
$MBL_ROOT = "$ESP_DRIVE\EFI\MBL"
if (-not (Test-Path $MBL_ROOT)) {
    New-Item -ItemType Directory -Path $MBL_ROOT -Force | Out-Null
}

# Clean any stale binaries from previous deployments
$stale_files = @("mbl.efi", "grubx64.efi", "shimx64.efi", "mmx64.efi")
foreach ($f in $stale_files) {
    $fp = Join-Path $MBL_ROOT $f
    if (Test-Path $fp) {
        Remove-Item $fp -Force
        Write-Host "  Removed old: $f" -ForegroundColor Gray
    }
}

# ---------------------------------------------------------------------------
# Step 4: Deploy binaries and configuration
# ---------------------------------------------------------------------------
Write-Host "[4/5] Copying system files..." -ForegroundColor Cyan

$FINAL_BINARY_NAME = "mbl.efi"
$BOOT_PATH = "\EFI\MBL\mbl.efi"

if ($use_shim) {
    Write-Host "  Searching for a signed Shim on the ESP..." -ForegroundColor Yellow

    # Search common Linux distro locations for a Microsoft-signed shim
    $SHIM_SEARCH_PATHS = @(
        "$ESP_DRIVE\EFI\Garuda\shimx64.efi",
        "$ESP_DRIVE\EFI\garuda\shimx64.efi",
        "$ESP_DRIVE\EFI\ubuntu\shimx64.efi",
        "$ESP_DRIVE\EFI\fedora\shimx64.efi",
        "$ESP_DRIVE\EFI\opensuse\shimx64.efi",
        "$ESP_DRIVE\EFI\debian\shimx64.efi",
        "$ESP_DRIVE\EFI\centos\shimx64.efi",
        "$ESP_DRIVE\EFI\BOOT\shimx64.efi"
    )

    $found_shim = $null
    foreach ($p in $SHIM_SEARCH_PATHS) {
        if (Test-Path $p) { $found_shim = $p; break }
    }

    if ($found_shim) {
        $found_dir = Split-Path $found_shim
        $mm_path = Join-Path $found_dir "mmx64.efi"

        Write-Host "    Shim located: $found_shim" -ForegroundColor Green
        Copy-Item $found_shim "$MBL_ROOT\shimx64.efi" -Force

        if (Test-Path $mm_path) {
            Copy-Item $mm_path "$MBL_ROOT\mmx64.efi" -Force
            Write-Host "    MokManager located and copied." -ForegroundColor Green
        }
        else {
            Write-Host "    WARNING: mmx64.efi not found alongside Shim." -ForegroundColor Red
            Write-Host "    MOK enrollment may not be available on first boot." -ForegroundColor Gray
        }

        # Also copy fbx64.efi (fallback) if present -- some Shim versions need it
        $fb_path = Join-Path $found_dir "fbx64.efi"
        if (Test-Path $fb_path) {
            Copy-Item $fb_path "$MBL_ROOT\fbx64.efi" -Force
            Write-Host "    Fallback binary (fbx64.efi) copied." -ForegroundColor Gray
        }

        # Shim loads the next-stage binary named "grubx64.efi" from its own directory
        $FINAL_BINARY_NAME = "grubx64.efi"
        $BOOT_PATH = "\EFI\MBL\shimx64.efi"
        Write-Host "    MBL will be deployed as 'grubx64.efi' (Shim compatibility)." -ForegroundColor Gray
    }
    else {
        Write-Host "    WARNING: No signed Shim found on any partition." -ForegroundColor Red
        Write-Host "    Falling back to standard mode. Manual BIOS hash enrollment required." -ForegroundColor Gray
        Write-Host "    See SECURE_BOOT.md for instructions." -ForegroundColor Gray
    }
}

Copy-Item $TARGET_BIN "$MBL_ROOT\$FINAL_BINARY_NAME" -Force
Write-Host "  Deployed: $FINAL_BINARY_NAME" -ForegroundColor Green

# Write config (preserve existing if present)
$config_path = "$MBL_ROOT\config.json"
if (-not (Test-Path $config_path)) {
    $config_content = @{
        timeout        = 10
        custom_entries = @()
    } | ConvertTo-Json
    Set-Content -Path $config_path -Value $config_content
    Write-Host "  Created default config.json" -ForegroundColor Gray
}
else {
    Write-Host "  Existing config.json preserved." -ForegroundColor Gray
}

# ---------------------------------------------------------------------------
# Step 5: Register single entry in UEFI NVRAM
# ---------------------------------------------------------------------------
Write-Host "[5/5] Registering in firmware NVRAM..." -ForegroundColor Cyan

$bcd_raw = bcdedit /copy "{bootmgr}" /d "Modern Boot Loader" 2>&1
if ($bcd_raw -match "{([a-fA-F0-9-]+)}") {
    $guid = "{$($matches[1])}"

    bcdedit /set $guid path $BOOT_PATH | Out-Null
    bcdedit /set "{fwbootmgr}" displayorder $guid /addfirst | Out-Null

    Write-Host "`n  MBL registered as the primary boot entry." -ForegroundColor Green
    Write-Host "  Boot Entry ID: $guid" -ForegroundColor Gray
    Write-Host "  Boot Path:     $BOOT_PATH" -ForegroundColor Gray

    if ($use_shim -and $FINAL_BINARY_NAME -eq "grubx64.efi") {
        Write-Host ""
        Write-Host "  ============================================================" -ForegroundColor Yellow
        Write-Host "  SECURE BOOT - ENROLLMENT REQUIRED (one-time)" -ForegroundColor Yellow
        Write-Host "  ============================================================" -ForegroundColor Yellow
        Write-Host ""
        Write-Host "  The MBL binary is unsigned. You must enroll it in MOK" -ForegroundColor White
        Write-Host "  (Machine Owner Key) before Shim will allow it to run." -ForegroundColor White
        Write-Host ""
        Write-Host "  OPTION A: Pre-stage enrollment from Linux (recommended)" -ForegroundColor Cyan
        Write-Host "    1. Boot into Garuda Linux (select it from BIOS boot menu)." -ForegroundColor White
        Write-Host "    2. Open a terminal and run:" -ForegroundColor White
        Write-Host "       cd /boot/efi" -ForegroundColor Gray
        Write-Host "       sudo bash /path/to/MBL/scripts/enroll_secureboot.sh" -ForegroundColor Gray
        Write-Host "    3. Enter a one-time password when prompted." -ForegroundColor White
        Write-Host "    4. Reboot. MokManager will ask for that password." -ForegroundColor White
        Write-Host "    5. Confirm enrollment. MBL will boot on all future starts." -ForegroundColor White
        Write-Host ""
        Write-Host "  OPTION B: Manual MokManager enrollment" -ForegroundColor Cyan
        Write-Host "    1. Reboot. MokManager (blue screen) will appear." -ForegroundColor White
        Write-Host "    2. Select 'Enroll hash from disk'." -ForegroundColor White
        Write-Host "    3. Navigate: EFI > MBL > grubx64.efi" -ForegroundColor White
        Write-Host "    4. Select the file and confirm with 'Yes'." -ForegroundColor White
        Write-Host "    5. Select 'Continue boot'." -ForegroundColor White
        Write-Host "    6. On next reboot, MBL will start normally." -ForegroundColor White
        Write-Host ""
        Write-Host "  OPTION C: BIOS hash enrollment" -ForegroundColor Cyan
        Write-Host "    1. Enter BIOS (F2/Del during POST)." -ForegroundColor White
        Write-Host "    2. Secure Boot > Key Management > Enroll Hash from Disk." -ForegroundColor White
        Write-Host "    3. Browse to EFI\MBL\grubx64.efi and confirm." -ForegroundColor White
        Write-Host "  ============================================================" -ForegroundColor Yellow
    }
}
else {
    Write-Host "  Manual step required: could not create BCD entry." -ForegroundColor Yellow
    Write-Host "  Run: bcdedit /set {bootmgr} path $BOOT_PATH"
}

Write-Host "`n  To unmount later: mountvol $ESP_DRIVE /D" -ForegroundColor Gray
Write-Host "  Restart to launch MBL." -ForegroundColor Cyan
