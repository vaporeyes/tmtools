---
id: TMT-086
type: bug
status: icebox
size: M
---

Title: Replay Viewer redoes per-run work every frame

## Description

replayview rebuilds and re-uploads every racing line and overlay buffer each frame (module.rs:395-411, gpu.rs:532-539), clones the whole map each frame (module.rs:232), re-parses a map file each frame in the map-only view and repaints forever at 10 fps after a failed load (module.rs:299,330).

## Acceptance Criteria

- [ ] Line and overlay vertices are cached per run and uploaded into a persistent buffer
- [ ] The map is borrowed, not cloned
- [ ] Parsed maps are cached and repaints are requested only while loading
