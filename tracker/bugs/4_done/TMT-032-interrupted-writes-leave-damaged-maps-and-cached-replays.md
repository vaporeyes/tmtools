---
id: TMT-032
type: bug
status: done
---

Title: Interrupted writes leave damaged maps and cached replays

## Description

Saving a map or caching a library download wrote in place, so a crash or full disk left damaged files that were reused later.

## Acceptance Criteria

- [x] write_atomically writes beside the target, syncs, and renames
- [x] Library downloads capped at 64 MB

## Commits

- 89ec21e
