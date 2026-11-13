---
id: TMT-036
type: bug
status: done
---

Title: GPU materials and textures from previous maps never freed

## Description

The material and texture caches only grew, so every map opened stayed in GPU memory.

## Acceptance Criteria

- [x] Cached materials hold the textures they bind
- [x] Unused entries are dropped after each map upload

## Commits

- 18ecef9
