---
id: TMT-034
type: bug
status: done
---

Title: Chunk handlers overrunning a skippable chunk go unnoticed

## Description

The chunk loop jumped back to the stated end, so overrun bytes were reread as the next chunk.

## Acceptance Criteria

- [x] Reading past a skippable chunk's end is an error

## Commits

- 01063af
