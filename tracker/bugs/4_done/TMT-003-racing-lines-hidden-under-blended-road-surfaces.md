---
id: TMT-003
type: bug
status: done
---

Title: Racing lines hidden under blended road surfaces

## Description

Road materials are blended and drawn after opaque parts, and racing lines were drawn before them without writing depth, so the road painted over them.

## Acceptance Criteria

- [x] Racing lines draw after blended surfaces
- [x] Lines still depth-test so geometry in front hides them

## Commits

- 43e0edc
