#!/usr/bin/env bash
# ============================================================================
# MBL - Secure Boot MOK Enrollment Script
# ============================================================================
# Run this script from your Linux installation AFTER deploying MBL via
# deploy_internal.ps1. It pre-stages the MOK (Machine Owner Key) enrollment
# so that on the next reboot, MokManager only asks for a password to confirm.
#
# USAGE:
#   sudo bash enroll_secureboot.sh [--sign | --disable-validation]
#
# MODES:
#   --sign                Self-sign MBL and enroll the signing certificate.
#                         (Default. Recommended for proper security.)
#   --disable-validation  Disable Shim's Secure Boot validation entirely.
#                         (Quick but less secure: Shim will accept any binary.)
#
# REQUIREMENTS:
#   - Must be run as root (sudo).
#   - ESP must be mounted (typically /boot/efi or /efi).
#   - 'mokutil' package must be installed.
#   - For --sign mode: 'sbsign', 'openssl' packages must be installed.
#
# GARUDA LINUX:
#   sudo pacman -S mokutil sbsigntools openssl
# ============================================================================

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

# ---------------------------------------------------------------------------
# Locate ESP
# ---------------------------------------------------------------------------
ESP=""
for candidate in /boot/efi /efi /boot; do
    if [ -d "$candidate/EFI" ]; then
        ESP="$candidate"
        break
    fi
done

if [ -z "$ESP" ]; then
    echo -e "${RED}ERROR: Cannot locate EFI System Partition.${NC}"
    echo "Mount it first: sudo mount /dev/<esp_partition> /boot/efi"
    exit 1
fi

MBL_DIR="$ESP/EFI/MBL"
MBL_BINARY="$MBL_DIR/grubx64.efi"
KEY_DIR="$MBL_DIR/keys"

# ---------------------------------------------------------------------------
# Root check
# ---------------------------------------------------------------------------
if [ "$EUID" -ne 0 ]; then
    echo -e "${RED}ERROR: This script must be run as root.${NC}"
    echo "Usage: sudo bash $0"
    exit 1
fi

# ---------------------------------------------------------------------------
# Mode selection
# ---------------------------------------------------------------------------
MODE="sign"
if [ "${1:-}" = "--disable-validation" ]; then
    MODE="disable"
elif [ "${1:-}" = "--sign" ]; then
    MODE="sign"
fi

echo ""
echo -e "${CYAN}============================================================${NC}"
echo -e "${CYAN}  MBL Secure Boot Enrollment${NC}"
echo -e "${CYAN}============================================================${NC}"
echo ""
echo -e "  ESP location:   ${GREEN}$ESP${NC}"
echo -e "  MBL binary:     ${GREEN}$MBL_BINARY${NC}"
echo -e "  Mode:           ${YELLOW}$MODE${NC}"
echo ""

# ---------------------------------------------------------------------------
# Validate
# ---------------------------------------------------------------------------
if [ ! -f "$MBL_BINARY" ]; then
    echo -e "${RED}ERROR: MBL binary not found at $MBL_BINARY${NC}"
    echo "Run deploy_internal.ps1 from Windows first."
    exit 1
fi

if ! command -v mokutil &> /dev/null; then
    echo -e "${RED}ERROR: 'mokutil' is not installed.${NC}"
    echo "Install it:"
    echo "  Garuda/Arch: sudo pacman -S mokutil"
    echo "  Ubuntu:      sudo apt install mokutil"
    echo "  Fedora:      sudo dnf install mokutil"
    exit 1
fi

# ---------------------------------------------------------------------------
# Mode: Disable Validation (quick but less secure)
# ---------------------------------------------------------------------------
if [ "$MODE" = "disable" ]; then
    echo -e "${YELLOW}Disabling Shim Secure Boot validation...${NC}"
    echo ""
    echo "You will be asked to create a one-time password."
    echo "Remember it -- MokManager will ask for it on next reboot."
    echo ""

    mokutil --disable-validation

    echo ""
    echo -e "${GREEN}Validation disable request staged.${NC}"
    echo ""
    echo "NEXT STEPS:"
    echo "  1. Reboot your PC."
    echo "  2. MokManager (blue screen) will appear."
    echo "  3. Select 'Change Secure Boot state'."
    echo "  4. Enter the password you just set (character by character)."
    echo "  5. Confirm the change."
    echo "  6. MBL will boot on all future starts."
    echo ""
    exit 0
fi

# ---------------------------------------------------------------------------
# Mode: Sign (recommended)
# ---------------------------------------------------------------------------
echo -e "${CYAN}Checking signing tools...${NC}"

if ! command -v sbsign &> /dev/null; then
    echo -e "${RED}ERROR: 'sbsign' is not installed.${NC}"
    echo "Install it:"
    echo "  Garuda/Arch: sudo pacman -S sbsigntools"
    echo "  Ubuntu:      sudo apt install sbsigntool"
    echo "  Fedora:      sudo dnf install sbsigntools"
    exit 1
fi

if ! command -v openssl &> /dev/null; then
    echo -e "${RED}ERROR: 'openssl' is not installed.${NC}"
    exit 1
fi

# Create key directory
mkdir -p "$KEY_DIR"

MOK_KEY="$KEY_DIR/MOK.key"
MOK_CRT="$KEY_DIR/MOK.crt"
MOK_DER="$KEY_DIR/MOK.der"

# Generate self-signed certificate (if not already present)
if [ -f "$MOK_KEY" ] && [ -f "$MOK_CRT" ]; then
    echo -e "  Existing MOK key pair found. Reusing.${NC}"
else
    echo -e "  Generating self-signed MOK key pair...${NC}"
    openssl req -new -x509 \
        -newkey rsa:2048 \
        -keyout "$MOK_KEY" \
        -out "$MOK_CRT" \
        -nodes \
        -days 3650 \
        -subj "/CN=MBL Secure Boot Key/"
    echo -e "  ${GREEN}Key pair created.${NC}"
fi

# Convert to DER format (required by mokutil)
openssl x509 -in "$MOK_CRT" -outform DER -out "$MOK_DER"

# Sign the MBL binary
echo -e "  Signing MBL binary with MOK key...${NC}"
sbsign --key "$MOK_KEY" --cert "$MOK_CRT" --output "$MBL_BINARY" "$MBL_BINARY"
echo -e "  ${GREEN}Binary signed.${NC}"

# Import certificate into MOK
echo ""
echo -e "${YELLOW}Importing MOK certificate...${NC}"
echo "You will be asked to create a one-time password."
echo "Remember it -- MokManager will ask for it on next reboot."
echo ""

mokutil --import "$MOK_DER"

echo ""
echo -e "${GREEN}============================================================${NC}"
echo -e "${GREEN}  MOK enrollment request staged successfully.${NC}"
echo -e "${GREEN}============================================================${NC}"
echo ""
echo "NEXT STEPS:"
echo "  1. Reboot your PC."
echo "  2. MokManager (blue screen) will appear automatically."
echo "  3. Select 'Enroll MOK'."
echo "  4. Select 'Continue'."
echo "  5. Enter the password you just set (character by character)."
echo "  6. Select 'Reboot'."
echo ""
echo "After enrollment, MBL will boot directly on every future start."
echo "The signing key is stored at: $KEY_DIR"
echo ""
