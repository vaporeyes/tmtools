---
id: TMT-072
type: bug
status: icebox
size: S
---

Title: TMX leaderboard paging has no page limit

## Description

crates/tmstandings/src/tmx.rs leaderboard loops while TMX says More. If the API ignores 'after' and repeats a page, the loop never ends (one request a second, the board growing in memory).

## Acceptance Criteria

- [ ] Paging stops after a page cap with the board marked incomplete
- [ ] A page whose last replay id doesn't advance is an error
- [ ] Tests for both
