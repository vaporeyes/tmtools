---
id: TMT-064
type: bug
status: done
size: S
---

Title: Upload checklist lists tied runs and remembers ticks per map instead of per time

## Description

The upload checklist cut off on the place a time would take, so a time tying the last place (place = cutoff + 1)
was dropped, while a tie, most often the same run already on TMX, was listed with no hint. Ticks were remembered per
map UID, so a better time set later showed as already uploaded.

## Acceptance Criteria

- [x] A tie is listed and sorted at the place it ties, and flagged as probably uploaded already
- [x] Ticks are remembered per map UID and time
- [x] README describes both
