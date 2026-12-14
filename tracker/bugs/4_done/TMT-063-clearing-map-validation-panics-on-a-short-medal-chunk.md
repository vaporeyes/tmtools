---
id: TMT-063
type: bug
status: done
size: S
---

Title: Clearing map validation panics on a short medal chunk

## Description

Clearing a map's validation wrote 0xFF over 16 bytes per medal chunk without checking the chunk held them, and
read the 0x0305B00A tip over the rest of the body instead of its own chunk. A short chunk panicked the Map Editor; a
tip running past its chunk silently overwrote the next one. The description header's times were unchecked too.

## Acceptance Criteria

- [x] Medal times are cleared only inside their own chunk; a chunk too short for them is an error
- [x] A description header cut before its times is an error instead of a panic
- [x] Tests cover a short 0x0305B004, a tip running into the next chunk, and a short header
