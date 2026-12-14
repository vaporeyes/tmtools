---
id: TMT-099
type: bug
status: icebox
size: S
---

Title: tmscene library test fails: a library map builds no scene

## Description

Found while verifying TMT-066. With TMTOOLS_REPLAY_DIR=~/dev/repos/gbx-tools-3d-node/library and
TMTOOLS_ASSETS_DIR=~/dev/repos/gbx-tools-3d-node/assets (the only local export with every TMF environment),
placement_matches_the_web_viewer passes but every_library_map_builds_a_scene panics at
crates/tmscene/tests/library.rs:75 with "library maps have blocks": build_map returns Ok(None) for one library
map. It fails the same way on main without TMT-066, so it predates that change. The exports in ~/dev/gbx-tools-assets
and assets-tmnf hold only Stadium and fail earlier ("The Speed environment isn't in the asset export").

## Acceptance Criteria

- [ ] Find which library replay builds no scene and why (no blocks, no size, needs the unlimiter, or another frame)
- [ ] Either build it or have the test skip maps build_map rightly refuses, saying which
- [ ] README names which asset export the library test needs
