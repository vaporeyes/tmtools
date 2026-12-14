---
id: TMT-100
type: bug
status: icebox
size: S
---

Title: scan_corpus test needs a gitignored fuzz corpus and fails in fresh checkouts

## Description

Found while verifying TMT-066. crates/tmstandings/tests/scan_corpus.rs reads fuzz/corpus/parse_replay, which is
gitignored, so cargo test --workspace fails with NotFound in any fresh checkout or factory worktree, while the
other tests that need local data skip when it is missing.

## Acceptance Criteria

- [ ] scan_corpus skips with a message when the corpus folder is missing, like the other data-dependent tests
- [ ] cargo test --workspace passes in a fresh worktree
