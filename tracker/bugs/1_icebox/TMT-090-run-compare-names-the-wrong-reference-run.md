---
id: TMT-090
type: bug
status: icebox
size: S
---

Title: Run Compare names the wrong reference run

## Description

When the focused run has no inputs, runcompare drops it and runs[0], another run, becomes the reference for deltas and warps, while the toolbar still names the focused run (crates/runcompare/src/module.rs:95,127).

## Acceptance Criteria

- [ ] The toolbar and stat table name the run actually used, or the module says the focused run has no inputs
