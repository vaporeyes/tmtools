---
id: TMT-060
type: bug
status: done
size: S
---

Title: Library password with a slash is saved to disk in plain text

## Description

The library URL's user and password ended at the first '/'. A password holding '/' (or '?', '#') left the
credentials in the URL, so the app saved the password to disk in plain text and skipped the HTTPS check on it.

## Acceptance Criteria

- [x] User and password run to the last '@', so a password with URL delimiters is split out and never saved
- [x] Percent-encoded user and password are sent decoded
- [x] An '@' in the path is still not taken for a user
