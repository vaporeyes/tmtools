---
id: TMT-091
type: bug
status: icebox
size: S
---

Title: Trajectory Map keeps the old map's view

## Description

trajmap sets fitted once and never resets it (crates/trajmap/src/module.rs:116), so opening another map keeps the view on the old map's area.

## Acceptance Criteria

- [ ] The view refits when the focused run's map changes
