---
id: TMT-087
type: bug
status: icebox
size: M
---

Title: Replay Viewer reloads the whole map when runs are shown or hidden

## Description

The scene key includes the set of vehicles (module.rs:341-351, loader.rs:52-55), so toggling a run with another car rebuilds the map, decodes every texture again, and flashes the wireframe. Each key spawns a load thread with no cancel, so quick toggles stack full loads. The key also ignores the asset store, so a new export folder keeps the old scene, and failed loads are never retried. Vehicles keep the day or night look of the first map that loaded them (gpu.rs:334-338).

## Acceptance Criteria

- [ ] The map scene and vehicle models load separately
- [ ] The ready scene stays drawn until its replacement lands, and replaced loads are cancelled
- [ ] The key includes the asset store; changing it clears failures
- [ ] Vehicles are keyed by name and night
