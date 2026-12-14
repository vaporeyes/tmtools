---
id: TMT-098
type: chore
status: icebox
size: M
---

Title: Load files off the UI thread with a bounded pool

## Description

Session spawns one thread per opened file (session.rs:171-178), so dropping 500 replays starts 500 parses at once; startup loads remembered files synchronously before the first frame (persist.rs:80); a loader panic reports no file name.

## Acceptance Criteria

- [ ] Loads go through a pool of available_parallelism workers
- [ ] Remembered files load in the background, with saved focus and visibility applied when they land
- [ ] A failed load names its file
