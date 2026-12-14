---
id: TMT-071
type: bug
status: icebox
size: S
---

Title: TAS script writes negative times wrongly

## Description

crates/tmreplay/src/export.rs:25 script_time(-1510) gives "-1.-51" and -500 gives "0.-50". TM2020 inputs start in the countdown with negative times. inputs_csv also truncates negative ticks toward zero.

## Acceptance Criteria

- [ ] script_time formats the sign once, then the absolute seconds and hundredths
- [ ] inputs_csv uses div_euclid for ticks
- [ ] Tests for -1510 and -500
