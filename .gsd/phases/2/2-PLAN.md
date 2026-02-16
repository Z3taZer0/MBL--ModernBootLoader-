# Phase 2: Graphics & Slint Integration

## Objective
Initialize the UEFI Graphics Output Protocol (GOP) and integrate the Slint UI framework to render the first modern interface elements.

## Tasks
1. **GOP Initialization**:
    - Locate the Graphics Output Protocol (GOP).
    - Query and set the best available video mode.
    - Implement a simple frame-buffer clear (raw pixel writing).
2. **Slint Integration**:
    - Add `slint` and `slint-build` dependencies to `Cargo.toml`.
    - Set up a build script (`build.rs`) for `.slint` files.
    - Create a basic `ui/main.slint` file with a premium design concept.
3. **Renderer Bridge**:
    - Implement the `slint::platform::Platform` trait for UEFI.
    - Map Slint's software renderer to the UEFI GOP frame-buffer.
4. **Interactive UI**:
    - Render a "Welcome to MBL" screen with a simple animation or button.
    - Handle keyboard input via Slint.

## Dependencies (Tentative)
- `slint = { version = "1.9", default-features = false, features = ["software-renderer", "compat-1-2"] }`
- `log` crate for structured logging.

## Success Criteria
- [ ] Screen resolution is correctly detected and set.
- [ ] A Slint-designed UI is displayed on the screen.
- [ ] The UI responds to keyboard input (e.g., highlighting a button).
