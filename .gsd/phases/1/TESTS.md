# TESTS.md — Phase 1 Verification

This file maps specific tests to the tasks in Phase 1 to ensure the foundation is rock solid.

## T1: Environment Check
- **Purpose**: Verify Rust target and toolchain.
- **Command**: `rustup target list --installed`
- **Expected Outcome**: `x86_64-unknown-uefi` should be in the list.
- **Cleanup**: N/A

## T2: Compilation Test
- **Purpose**: Ensure the project builds as a valid UEFI PE binary.
- **Command**: `cargo build --target x86_64-unknown-uefi`
- **Expected Outcome**: File at `target/x86_64-unknown-uefi/debug/mbl.efi` exists.
- **Verification Tool**: Use `file` command (if available) or check headers for `PE32+ executable (EFI application)`.

## T3: Runtime Output Test
- **Purpose**: Verify the "Hello World" executes in a UEFI environment.
- **Command**: `make run` (or equivalent runner script)
- **Manual Verification**: 
    1. QEMU window opens.
    2. Text "MBL: Modern Boot Loader Starting..." is displayed in yellow or white on black background.
    3. The system does not crash or instantly reboot.

## T4: Static Analysis
- **Purpose**: Ensure no unintended standard library usage.
- **Command**: `cargo clippy --target x86_64-unknown-uefi`
- **Expected Outcome**: No errors regarding `std` or missing lang items.
