---
id: TMT-085
type: bug
status: icebox
size: S
---

Title: Library downloads are lost or mixed up between services

## Description

Clicking Library while a download is pending calls refresh(), which drops the download's receiver: the file is cached but never opened (tmtools-app main.rs:101, library.rs:147-157). The download cache is keyed only by library id, so two services with the same id share one file.

## Acceptance Criteria

- [ ] A pending download survives opening the library list
- [ ] The cache folder is keyed by service as well as id
