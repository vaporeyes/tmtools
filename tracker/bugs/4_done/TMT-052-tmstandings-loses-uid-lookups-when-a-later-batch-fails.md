---
id: TMT-052
type: bug
status: done
size: S
---

Title: tmstandings loses UID lookups when a later batch fails

## Description

UID lookups go to TMX 50 per request, but `Client::track_ids` returns only after every batch succeeds, and
main caches the answers only then. With ~1300 autosaves (26 batches), a failure in batch 20 throws away the
19 answered batches, and the next run asks for them again.

## Acceptance Criteria

- [x] Each answered batch is cached as soon as it arrives
- [x] A failed batch leaves earlier batches cached and later batches still tried
- [x] A test reproduces the loss with a batch that fails after one that succeeds
