---
phase: 7
plan: 1
wave: 1
---

# Plan 7.1: Graphical Icons & DPI Scaling

## Objective

Enhance MBL with high-performance graphical icons (no_std) and dynamic UI scaling to ensure a premium experience on high-resolution (4K) displays.

## Context

- .gsd/ROADMAP.md
- src/icons.rs
- src/platform.rs
- ui/main.slint

## Tasks

<task type="auto">
  <name>BMP Icon Integration</name>
  <files>src/icons.rs</files>
  <action>
    - Fix the BMP parsing logic in `src/icons.rs`.
    - Ensure `tinybmp` correctly iterates over pixels and maps them to Slint's `SharedPixelBuffer`.
    - Avoid hardcoded debug colors; use the actual BMP data.
  </action>
  <verify>cargo build --release</verify>
  <done>BMP files from 'assets/' are correctly rendered in the UI cards.</done>
</task>

<task type="auto">
  <name>Dynamic UI Scaling (4K Support)</name>
  <files>src/platform.rs</files>
  <action>
    - Detect screen resolution in `UefiPlatform::new`.
    - Set the `scale_factor` property (1.0 for 1080p, 2.0 for 4K).
    - Sync the `scale_factor` with Slint's `WindowEvent::ScaleFactorChanged`.
  </action>
  <verify>.\test_mbl.ps1 (Option 2: 4K)</verify>
  <done>UI elements scale correctly in QEMU 4K simulation.</done>
</task>

## Success Criteria

- [ ] Icons appear correctly on all boot entries.
- [ ] UI fills the screen appropriately on 4K resolutions without being "tiny".
- [ ] System remains within no_std constraints and tiny binary size.
