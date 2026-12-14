---
id: TMT-077
type: bug
status: icebox
size: M
---

Title: Changing a map's author shifts its lookback strings

## Description

tmedit rewrite_common_header (crates/tmedit/src/map.rs:450-468) re-encodes the first four fields but copies the tail as is, and the tail's decoration ident can refer by slot to strings introduced earlier. On a Nadeo map, set_author("me") turns the decoration author into "me". The block-chunk author swap (map.rs:400-403) also assumes no other string equals the old author, which is false for "Nadeo".

## Acceptance Criteria

- [ ] Header fields that carry ids are re-emitted through the same Writer, or the edit is refused
- [ ] The block-chunk swap compares lookback tables structurally
- [ ] A test on a Nadeo-authored header
