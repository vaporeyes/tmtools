---
id: TMT-057
type: bug
status: done
size: S
---

Title: Zero-byte samples turn a tiny replay into gigabytes of samples

## Description

A ghost sample with no bytes was read as a whole default sample. A crafted ghost could list thousands of empty
samples, 4 header bytes each in the new format or none at all in the old, so 15 KB of zlib became 564 MB of samples.

## Acceptance Criteria

- [x] An empty sample is an error, in both the new and the old (Nations ESWC) sample formats
- [x] Tests cover per-sample sizes of 0 and old-format offsets that leave each sample empty
- [x] All 1231 replays in the local corpus and the parity folder still parse, and the parity test passes
