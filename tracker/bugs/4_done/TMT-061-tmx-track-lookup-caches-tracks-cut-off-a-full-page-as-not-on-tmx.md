---
id: TMT-061
type: bug
status: done
size: S
---

Title: TMX track lookup caches tracks cut off a full page as not on TMX

## Description

A track lookup asked TMX for as many rows as UIDs and ignored More. A UID uploaded twice takes two rows, so UIDs
at the end of a batch of 50 were cut off, recorded as not on TMX, and cached that way for a week.

## Acceptance Criteria

- [x] When TMX says More, the UIDs it left out are asked for again
- [x] A full page that answers none of the missing UIDs is an error instead of a loop or a wrong 'not on TMX'
