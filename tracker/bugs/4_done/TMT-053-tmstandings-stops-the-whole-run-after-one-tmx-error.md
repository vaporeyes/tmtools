---
id: TMT-053
type: bug
status: done
size: S
---

Title: tmstandings stops the whole run after one TMX error

## Description

After the first TMX error, tmstandings sends no more requests and marks every remaining track "not checked".
One timeout on track 300 of a 1300-track run (about 22 minutes) wastes the other 1000. Transient errors should
be retried politely, and the run should stop only when TMX keeps failing.

## Acceptance Criteria

- [x] Timeouts, connection errors, 429 and 5xx are retried twice, after a pause that grows (5 s, then 15 s)
- [x] A 429 or 503 Retry-After is honored, capped at 2 minutes
- [x] Other answers, such as 404, are not retried
- [x] A track that still fails is marked "not checked" and the run goes on
- [x] After 3 tracks or batches fail in a row, no more requests are sent and the rest show why
