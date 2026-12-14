---
id: TMT-080
type: bug
status: icebox
size: S
---

Title: Dropping clips trusts a byte-pattern guess

## Description

tmedit's find_chunk (crates/tmedit/src/tail.rs:44-46, 148-160) scans clip bytes for any 4 bytes that look like 0x03043022 or 0x03043028. drop_clips uses the result even when the tail isn't understood, so a false match cuts the body in the wrong place and a corrupt map is written.

## Acceptance Criteria

- [ ] drop_clips refuses unless the tail is understood
- [ ] After dropping, the new body's tail must read back understood or the edit is rolled back
