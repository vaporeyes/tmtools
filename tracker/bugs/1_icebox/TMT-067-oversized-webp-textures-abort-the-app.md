---
id: TMT-067
type: bug
status: icebox
size: S
---

Title: Oversized WebP textures abort the app

## Description

crates/tmassets/src/texture.rs:19 decodes whatever dimensions the WebP header claims. A 16383x16383 header allocates about 1 GB, plus more for the RGB to RGBA conversion; allocation failure aborts the process, or kills the browser tab. TMF textures are at most 2048 across.

## Acceptance Criteria

- [ ] Textures over 4096 on a side are an error before decoding
- [ ] A test with an oversized header
