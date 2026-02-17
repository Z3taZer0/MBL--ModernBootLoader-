---
phase: 8
plan: 1
wave: 1
---

# Plan 8.1: MBL Configuration Tool (MBL-Config) - Architecture & Prototype

## Objective

Design and implement a Windows GUI application (`mbl-config`) that allows users to safely modify `EFI/MBL/config.json`, customize themes, and manage boot entries without manually editing JSON files.

## Context

- .gsd/ROADMAP.md
- src/config.rs (JSON Schema Source)

## Tasks

<task type="auto">
  <name>Project Setup & Architecture</name>
  <files>tools/mbl-config/Cargo.toml, tools/mbl-config/src/main.rs</files>
  <action>
    - Initialize a new Rust workspace member `tools/mbl-config`.
    - Select a light GUI framework (e.g., `eframe` / `egui`) for immediate mode simplicity and cross-platform support.
    - Define the shared `Config` struct (imported from `mbl` or duplicated for decoupled safety).
  </action>
  <verify>cargo run -p mbl-config</verify>
  <done>Empty GUI window launches successfully.</done>
</task>

<task type="auto">
  <name>Configuration Editor Logic</name>
  <files>tools/mbl-config/src/main.rs, tools/mbl-config/src/app.rs</files>
  <action>
    - Implement "Open EFI Partition" button (mounts EFI if needed, or asks user for path).
    - Parse `config.json` into the UI state.
    - Create a form to edit `timeout`, `default_entry`, and add/remove `custom_entries`.
    - Serialize and save back to JSON validation.
  </action>
  <verify>Run tool, edit a value, verify JSON file updates.</verify>
  <done>Can successfully read and write valid mbl config files.</done>
</task>

## Success Criteria

- [ ] Tool compiles and runs on Windows.
- [ ] Users can change boot timeout and add a custom entry via GUI.
- [ ] Generated JSON is valid and accepted by the MBL bootloader.
