---
id: TMT-070
type: bug
status: icebox
size: S
---

Title: Crafted sample times overflow i32 subtraction

## Description

Analysis code subtracts sample times as i32: replay.rs:177, gap.rs:36 and 155-159, distance.rs:19, slides.rs:96, track.rs:72 (summed in HoldStats::of), report.rs:61-67, tmgen learn.rs:150. TM2020 records before version 11 take raw per-state times, so neighbours can be i32::MIN and i32::MAX: a panic in debug builds and garbage in release.

## Acceptance Criteria

- [ ] Ghost times are checked once after parsing: sorted, no overflowing gaps
- [ ] Or the subtractions widen to i64 or saturate
- [ ] A test with extreme neighbouring times
