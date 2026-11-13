---
id: TMT-039
type: bug
status: done
---

Title: Crafted mesh bodies inflate without limit

## Description

decode_solid inflated the whole deflate stream, so a small crafted mesh could take any amount of memory.

## Acceptance Criteria

- [x] Bodies past 256 MiB are an error

## Commits

- 42f9685
