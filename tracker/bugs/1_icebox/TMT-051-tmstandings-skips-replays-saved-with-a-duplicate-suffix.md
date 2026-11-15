---
id: TMT-051
type: bug
status: icebox
size: S
---

Title: tmstandings skips replays saved with a duplicate suffix

## Description

A replay downloaded twice is saved as `Name.Replay(1).Gbx`. The tmstandings scan only takes
files ending in `.replay.gbx`, so these are ignored silently, and not listed as skipped.
Seen in the fuzz corpus: `A07_Loupphok.___(00'22''586) 22M.Replay(1).Gbx`.

## Acceptance Criteria

- [ ] A `.Replay(N).Gbx` file is scanned like any other replay
- [ ] Other `.gbx` files are still ignored
