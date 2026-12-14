---
id: TMT-075
type: bug
status: backlog
size: S
---

Title: Map Editor discards unsaved edits without asking

## Description

Doc::dirty is set but never read (crates/mapedit/src/doc.rs). Open map, picking a loaded map, and New track all replace an edited document silently.

## Acceptance Criteria

- [ ] Replacing a dirty document asks first
- [ ] drop_clips is undoable and clears redo
- [ ] A failed place leaves no empty undo step
