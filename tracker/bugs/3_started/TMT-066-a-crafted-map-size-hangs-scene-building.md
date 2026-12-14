---
id: TMT-066
type: bug
status: started
size: S
---

Title: A crafted map size hangs scene building

## Description

tmscene's base_zone_blocks loops over size[0] x size[2] straight from the map file (crates/tmscene/src/placement.rs:306-322). A size of 100000 makes about 1e10 iterations: the loader thread pegs a CPU and runs out of memory natively, and the browser tab freezes since the scene builds on the UI thread there. Block coordinates are u8, so real maps are at most 255 per axis.

## Acceptance Criteria

- [x] build_map and plan_blocks refuse a size outside 0..=255 on any axis
- [x] A test with a huge size returns at once
- [x] Task: size guard in tmscene build_map and plan_blocks (branch tmt-066-map-size-limit)
