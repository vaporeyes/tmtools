---
id: TMT-078
type: bug
status: icebox
size: S
---

Title: A failed map edit leaves the map half-changed

## Description

set_identity, clear_validation and set_author (crates/tmedit/src/map.rs:311-375) change the body and chunk before a header rewrite that can still fail, leaving the body changed and the headers not.

## Acceptance Criteria

- [ ] Each edit computes its new body and headers first and applies them together
- [ ] A test where the header rewrite fails leaves the map unchanged
