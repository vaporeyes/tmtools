---
id: TMT-031
type: bug
status: done
---

Title: Opening large replays freezes the UI

## Description

Replays were read and parsed on the UI thread, and textures were mipmapped inside the renderer lock.

## Acceptance Criteria

- [x] Files load on a background thread and join the session in open order
- [x] The scene loader builds mip chains off the render thread
- [x] Oversized textures fall back to the untextured material

## Commits

- 5b63bca
