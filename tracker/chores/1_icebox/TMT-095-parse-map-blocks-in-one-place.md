---
id: TMT-095
type: chore
status: icebox
size: M
---

Title: Parse map blocks in one place

## Description

tmreplay::read_block (lossy) and tmedit::read_block_chunk (lossless) parse the same layout independently, and tmedit patches bytes at offsets from the inspector's trace_body.

## Acceptance Criteria

- [ ] One lossless block parser, with MapBlock derived from it
- [ ] tmedit finds medal times through its own typed walk instead of trace_body
