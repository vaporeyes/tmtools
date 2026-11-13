---
id: TMT-022
type: bug
status: done
---

Title: Edited maps keep their old validation

## Description

A map saved from the Map Editor kept its medal and author times and checkpoint list, though it is a new map whose old author time is not its own.

## Acceptance Criteria

- [x] Map::clear_validation unsets medal and author times in all headers and the body
- [x] The stored checkpoint list is dropped for the game to rebuild
- [x] Map Editor saves clear validation

## Commits

- 64abb20
