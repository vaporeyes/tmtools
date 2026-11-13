---
id: TMT-041
type: bug
status: done
---

Title: trunk serve rebuilds in a loop over the asset link

## Description

Trunk followed dist/api to the export's real path outside the ignored dist folder, so each build's link triggered another build.

## Acceptance Criteria

- [x] trunk serve watches only the app's own files

## Commits

- 2ebd08c
