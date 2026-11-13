---
id: TMT-028
type: bug
status: done
---

Title: Malformed files exhaust memory or stack or hang the parsers

## Description

Size and count fields read from a file could make the parsers reserve gigabytes, recurse until stack overflow, or spin for minutes on a few bytes, aborting or freezing the app.

## Acceptance Criteria

- [x] LZO and zlib bodies capped
- [x] Pre-allocations clamped to remaining bytes
- [x] Depth limits on reference folders, node references, and mesh nodes
- [x] Zero-cost counts rejected or bounded
- [x] Checked time arithmetic
- [x] cargo-fuzz targets for replay and mesh parsing run clean

## Commits

- fe26b11
