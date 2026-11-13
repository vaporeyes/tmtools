---
id: TMT-037
type: bug
status: done
---

Title: NaN seek makes the saved session unreadable

## Description

seek clamped NaN to NaN, which saved as null in JSON, so the session failed to load and every remembered file and setting was lost.

## Acceptance Criteria

- [x] NaN seeks are ignored

## Commits

- eeeff51
