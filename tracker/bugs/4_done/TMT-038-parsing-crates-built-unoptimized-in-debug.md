---
id: TMT-038
type: bug
status: done
---

Title: Parsing crates built unoptimized in debug

## Description

profile.dev.package."*" matches dependencies only, so gbx, tmreplay, and tmassets built at opt-level 0 despite the profile comment.

## Acceptance Criteria

- [x] Workspace parsing crates get explicit overrides
- [x] A 53-minute replay parses in 16 ms instead of 76 ms in debug

## Commits

- 0705c40
