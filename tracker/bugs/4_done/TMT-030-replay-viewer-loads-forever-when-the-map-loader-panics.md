---
id: TMT-030
type: bug
status: done
---

Title: Replay Viewer loads forever when the map loader panics

## Description

A panicking background scene load disconnected its channel, but poll kept answering still loading, so the viewer spun forever.

## Acceptance Criteria

- [x] A disconnected loader shows an error
- [x] The failed map is not restarted every frame

## Commits

- 23e5e53
