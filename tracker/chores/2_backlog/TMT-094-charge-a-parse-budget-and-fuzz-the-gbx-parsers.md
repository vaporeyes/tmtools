---
id: TMT-094
type: chore
status: backlog
size: M
---

Title: Charge a parse budget and fuzz the Gbx parsers

## Description

Each allocation in gbx and tmreplay is capped, but nothing caps the total decoded for one file, which is how TMT-056 and TMT-057 got through. A ParseLimits budget charged on every allocation would close the class, and cargo fuzz targets with a memory limit would have found them.

## Acceptance Criteria

- [ ] A per-file budget of decoded bytes and samples is passed through the readers
- [ ] cargo fuzz targets for GbxFile::parse, parse_replay, parse_challenge and Map::parse
