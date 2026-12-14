---
id: TMT-089
type: bug
status: icebox
size: M
---

Title: Gap lookups scan every sample on the UI thread

## Description

tmreplay::gap::closest_pass scans every segment even with a time window, so live_gap_ms, TimeWarp::new and gaps_at_samples cost O(n*m). Input Scope calls it twice per hold row per frame (module.rs:400,428), Run Report per slide per frame, and Run Compare builds a warp per run on the UI thread with a cache never pruned.

## Acceptance Criteria

- [ ] closest_pass narrows to the window with partition_point
- [ ] Per-row and per-slide results are cached per run pair instead of computed each frame
- [ ] Run Compare's warp cache is pruned when files close
