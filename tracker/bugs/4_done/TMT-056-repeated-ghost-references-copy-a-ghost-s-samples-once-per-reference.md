---
id: TMT-056
type: bug
status: done
size: S
---

Title: Repeated ghost references copy a ghost's samples once per reference

## Description

A replay body lists its ghosts as node references, and a crafted file can name the same ghost node again and
again. Each repeat deep-copied the ghost's samples, so a 1.3 KB replay grew to 2.5 GB.

## Acceptance Criteria

- [x] A ghost node named more than once in 0x03093004 or 0x03093014 is taken once
- [x] A test builds a body naming one ghost three times and reads one ghost
