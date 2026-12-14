---
id: TMT-079
type: bug
status: icebox
size: M
---

Title: Deleting or copying blocks breaks node references

## Description

Skin.node and Extras.waypoint hold raw node bytes, and a repeated node is only its 4-byte index (crates/tmedit/src/map.rs:171-191). Removing the block that first defined a node leaves later repeats dangling; copying a defining block writes the same node index twice.

## Acceptance Criteria

- [ ] Nodes are renumbered on write, or each first use re-emits the full node
- [ ] Tests delete a defining block and copy one
