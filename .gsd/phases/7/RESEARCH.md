# Research: Phase 7 (Icons & Scaling)

## Problem: BMP Icons Appearing Blank

During implementation, icons were correctly mapped to entries but appeared blank (colored squares worked).

### Diagnosis

1. **Background Overlap**: Initial conversion used solid black backgrounds, blending into the dark UI.
2. **tinybmp Iteration**: The `pixels()` iterator might require specific color type matching (`Rgb888`) and is bottom-up in the raw BMP spec.
3. **Memory Buffers**: Transitioning from `Rgb8` to `Rgba8` is necessary for stable rendering in Slint's UEFI platform.

### Solution Path

- Re-convert PNGs to 32-bit BMPs with transparent backgrounds.
- Explicitly use `Rgba8Pixel` in Slint.
- Implement a 1:1 pixel copy loop in `src/icons.rs`.

## Scaling Logic

### Detection

The UEFI `GraphicsOutput` protocol provides `ModeInfo`. We can use `info.horizontal_resolution()` to determine DPI.

### Scale Mapping

- < 2560px: 1.0x (Standard)
- 2560px - 3840px: 1.5x (HI-DPI)
- > = 3840px: 2.0x (4K)

Slint handles the physical-to-logical translation if the `scale_factor` is set correctly in the `WindowAdapter`.
