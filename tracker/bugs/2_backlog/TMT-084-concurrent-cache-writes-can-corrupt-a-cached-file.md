---
id: TMT-084
type: bug
status: backlog
size: S
---

Title: Concurrent cache writes can corrupt a cached file

## Description

tmtools-core write_atomically (files.rs:10) always writes <path>.part, so two app instances downloading the same library replay interleave into one file and rename it into place, where it is reused forever. tmstandings' cache writes with std::fs::write, non-atomic. Run Report exports also write non-atomically.

## Acceptance Criteria

- [ ] The temporary file has a unique name
- [ ] tmstandings cache and Run Report exports write atomically
- [ ] A cached library replay that fails to parse is deleted and downloaded again
