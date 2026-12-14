---
id: TMT-074
type: bug
status: icebox
size: S
---

Title: Map Editor re-parses a replay every frame when it has no map

## Description

crates/mapedit/src/module.rs:622-629 auto-opens the focused replay's map while no document is open and no message is set. When the replay has no embedded map, open_bytes fails, message stays None, and every repaint parses the whole replay again. It also never falls back to a loaded map file.

## Acceptance Criteria

- [ ] The auto-open is tried once per focused file
- [ ] On failure it tries the first loaded map file, then shows why
