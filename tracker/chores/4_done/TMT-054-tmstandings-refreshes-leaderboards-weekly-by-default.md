---
id: TMT-054
type: chore
status: done
size: S
---

Title: tmstandings refreshes leaderboards weekly by default

## Description

Cached leaderboards expire after 24 hours, so a daily rerun over ~1300 autosaves crawls TMX for ~22 minutes
every day. Leaderboards on old tracks rarely change; a week is a gentler default.

## Acceptance Criteria

- [x] `--max-age-hours` defaults to 168, in the usage text and the README
