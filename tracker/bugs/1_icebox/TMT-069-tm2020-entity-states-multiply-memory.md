---
id: TMT-069
type: bug
status: icebox
size: S
---

Title: TM2020 entity states multiply memory

## Description

crates/tmreplay/src/entrecord.rs:103-139 allocates an (i32, Vec) per state. Before version 11 each 9-byte empty state takes 32 bytes; in version 11 a size of 0 passes the bound check and each 4-byte state takes 32 bytes, so 256 MiB inflated becomes about 2 GB. Non-vehicle entities are kept in full too.

## Acceptance Criteria

- [ ] States shorter than a vehicle state are refused or skipped
- [ ] Non-vehicle entity states are skipped instead of kept
- [ ] A test with zero-size states
