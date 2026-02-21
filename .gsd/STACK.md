# Technology Stack

> Last updated: 2026-02-21

## Runtime

| Technology | Version      | Purpose                                       |
| ---------- | ------------ | --------------------------------------------- |
| UEFI       | 2.x          | Core system environment (no OS)               |
| Rust       | 2021 Edition | Implementation language (`no_std`, `no_main`) |

## Dependencies

### Production

| Package      | Version | Purpose                                                           |
| ------------ | ------- | ----------------------------------------------------------------- |
| `uefi`       | 0.36.1  | UEFI protocol abstraction (`alloc`, `global_allocator`, `logger`) |
| `slint`      | 1.15.1  | UI framework (`renderer-software`, `unsafe-single-threaded`)      |
| `log`        | 0.4     | Logging facade                                                    |
| `serde`      | 1.0.228 | Serialization (`derive`, `alloc`; `no default-features`)          |
| `serde_json` | 1.0.149 | JSON parsing (`alloc`; `no default-features`)                     |

### Build

| Package       | Version | Purpose                                |
| ------------- | ------- | -------------------------------------- |
| `slint-build` | 1.15.1  | Compiles `.slint` files into Rust code |

## Toolchain

| Component     | Value                                                                     |
| ------------- | ------------------------------------------------------------------------- |
| Channel       | `stable-x86_64-pc-windows-gnu`                                            |
| Target        | `x86_64-unknown-uefi`                                                     |
| Build profile | `release` (LTO off, `opt-level = 'z'`, `panic = 'abort'`, `strip = true`) |

## External Tools

| Tool                        | Purpose                  |
| --------------------------- | ------------------------ |
| QEMU (`qemu-system-x86_64`) | Virtualized UEFI testing |
| OVMF (`OVMF.fd`)            | UEFI firmware for QEMU   |

## Infrastructure

| Service          | Provider | Purpose                                            |
| ---------------- | -------- | -------------------------------------------------- |
| ESP              | Hardware | EFI System Partition for binary and config storage |
| GOP              | UEFI     | Graphics display output                            |
| SimpleFileSystem | UEFI     | File access on FAT32 ESP volumes                   |

## Configuration

| Variable         | Type    | Default | Location              |
| ---------------- | ------- | ------- | --------------------- |
| `timeout`        | Integer | `10`    | `EFI/MBL/config.json` |
| `custom_entries` | Array   | `[]`    | `EFI/MBL/config.json` |
