---
id: TMT-068
type: bug
status: icebox
size: S
---

Title: Mesh node breadth has no limit

## Description

crates/tmassets/src/solid.rs:120 caps node depth but not the number of children. A 256 MB inflated body (from about 256 KB of deflate) can encode about 32M minimal nodes of about 250 bytes each, roughly 8 GB.

## Acceptance Criteria

- [ ] A node budget (about 100000) is charged in read_node
- [ ] MAX_BODY_LEN drops to about 64 MB (real meshes are about 20 MB)
- [ ] A test with a wide node list
