---
id: TMT-088
type: bug
status: icebox
size: S
---

Title: Replay Viewer GPU uploads can panic on edge sizes

## Description

ensure_targets (gpu.rs:291) doesn't clamp render targets to max_texture_dimension_2d, so a 5K display at 2x trips a wgpu validation panic. 0x0 textures aren't rejected (gpu.rs:357), flip_rows panics on short RGBA (gpu.rs:709), and mesh upload indexes normals and uvs per position (gpu.rs:479) without checking lengths.

## Acceptance Criteria

- [ ] Render targets are clamped to the device limit
- [ ] Zero-size textures, short RGBA, and mismatched mesh arrays are rejected off the UI thread
