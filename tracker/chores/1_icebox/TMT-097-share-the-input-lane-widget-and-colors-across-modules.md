---
id: TMT-097
type: chore
status: icebox
size: M
---

Title: Share the input lane widget and colors across modules

## Description

The piano-roll lanes are near copies in inputscope and runcompare (which depends on inputscope just for TimeView), skidmark geometry exists twice (replayview skid_paths, trajmap skid_marks), run_identity four times, and input colors are copied into five crates though tmtools_core::theme exists.

## Acceptance Criteria

- [ ] TimeView and the lane widget live in tmtools-core
- [ ] One skidmark geometry and one run identity
- [ ] Input colors come from the theme
