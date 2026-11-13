---
id: TMT-035
type: chore
status: done
---

Title: Keep Session state behind methods

## Description

Modules wrote Session's files, runs, focus, and clock fields directly, so nothing stopped invalid focus or speed values.

## Acceptance Criteria

- [x] Fields are crate-private with read accessors
- [x] Changes go through validating setters

## Commits

- 04a9474
