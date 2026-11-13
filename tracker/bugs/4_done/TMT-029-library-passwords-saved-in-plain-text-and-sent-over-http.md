---
id: TMT-029
type: bug
status: done
---

Title: Library passwords saved in plain text and sent over HTTP

## Description

The library URL's user:password was saved as-is in the plain-text session file and could be sent over plain http.

## Acceptance Criteria

- [x] The saved URL drops credentials
- [x] Passwords are only sent over https or http to localhost

## Commits

- d1f08f9
