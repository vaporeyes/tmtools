---
id: TMT-093
type: bug
status: icebox
size: S
---

Title: tmstandings output shares absolute home paths

## Description

CSV, JSON and the checklist now carry absolute replay paths such as /Users/<name>/..., and leaderboard results are likely to be shared.

## Acceptance Criteria

- [ ] CSV and JSON carry paths relative to the scanned folder
- [ ] The checklist keeps absolute paths, since copying them is its purpose
