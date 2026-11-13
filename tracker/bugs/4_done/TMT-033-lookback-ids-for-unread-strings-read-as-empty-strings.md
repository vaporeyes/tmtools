---
id: TMT-033
type: bug
status: done
---

Title: Lookback IDs for unread strings read as empty strings

## Description

A reference to an unread lookback slot read as an empty string, hiding a misread or corrupt file.

## Acceptance Criteria

- [x] Such a reference is an error naming the ID

## Commits

- 8e1fc18
