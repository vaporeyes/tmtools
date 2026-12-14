---
id: TMT-076
type: bug
status: icebox
size: M
---

Title: Map Editor generation blocks the UI thread

## Description

crates/mapedit/src/module.rs:192-225 runs tmgen::read_library (reads and parses every replay in a folder) and tmgen::generate on the UI thread, so the window stops responding for large folders.

## Acceptance Criteria

- [ ] Library reading and generation run on a worker thread
- [ ] The buttons are disabled with a spinner while it runs
