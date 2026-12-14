---
id: TMT-073
type: bug
status: backlog
size: S
---

Title: One bad value loses the whole saved session

## Description

crates/tmtools-core/src/persist.rs deserializes SavedSession strictly. A field added without a default makes every existing save unreadable; a NaN split point saves as null and the session no longer loads; and when serializing fails, to_json writes "" over the previous session.

## Acceptance Criteria

- [ ] SavedSession takes #[serde(default)]
- [ ] Non-finite split points are dropped on save
- [ ] A failed serialization leaves the stored session alone
- [ ] Load errors are logged instead of dropped with .ok()
