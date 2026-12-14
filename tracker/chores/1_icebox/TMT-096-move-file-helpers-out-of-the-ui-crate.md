---
id: TMT-096
type: chore
status: icebox
size: S
---

Title: Move file helpers out of the UI crate

## Description

tmtools-core depends on eframe and wgpu only to re-export RenderState, so tmstandings can't reuse write_atomically without pulling in the GUI stack.

## Acceptance Criteria

- [ ] write_atomically lives in a crate with no UI dependencies
- [ ] tmstandings uses it
