---
id: TMT-059
type: bug
status: done
size: S
---

Title: Telemetry panics in Distance mode when its totals don't match the run

## Description

Telemetry kept distance totals only for visible runs and never dropped them. With every run hidden, a click on a
plot in Distance mode sought in empty totals and panicked; and a file opened where a closed one had been could pick
up the closed file's totals and index past their end.

## Acceptance Criteria

- [x] The focused run always has totals, visible or not
- [x] Totals of closed runs are dropped, and totals whose length doesn't match their run are rebuilt
- [x] Tests cover a hidden focus and a stale entry; a stale entry of the same length is left to TMT-065
