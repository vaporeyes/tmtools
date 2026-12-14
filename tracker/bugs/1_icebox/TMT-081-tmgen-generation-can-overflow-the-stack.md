---
id: TMT-081
type: bug
status: icebox
size: S
---

Title: tmgen generation can overflow the stack

## Description

tmgen Search::extend (crates/tmgen/src/generate.rs:323-361) recurses once per block, limited only by length * 2 and a 25k budget, which can approach 15k frames. Settings also divide by size[0] / 2 and wanted + 1 unchecked.

## Acceptance Criteria

- [ ] extend is an iterative search with an explicit stack
- [ ] Settings are validated: size at least 4 and counts that can't overflow
