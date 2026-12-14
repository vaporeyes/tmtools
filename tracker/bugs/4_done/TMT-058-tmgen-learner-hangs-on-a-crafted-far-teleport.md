---
id: TMT-058
type: bug
status: done
size: S
---

Title: tmgen learner hangs on a crafted far teleport

## Description

tmgen's learner walks each segment between two samples in 2-unit steps. Speeds come from a packed log
magnitude, so a crafted replay can claim a speed that lets a 1e13-unit jump pass the teleport check, and the walk
then runs about 1e13 steps: one such file in a library folder hangs tmgen and the Map Editor's generator.

## Acceptance Criteria

- [x] A segment longer than the Stadium map's diagonal, or NaN, ends the path like a respawn
- [x] A test with a 1e13-unit jump at a crafted speed returns at once
