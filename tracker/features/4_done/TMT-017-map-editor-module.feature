# id: TMT-017
# type: feature
# status: done

Feature: Map Editor module

  A top-down, level-by-level block editor for map files and replays' embedded maps.
  Landed in 34dc4f4.

  Scenario: Edit blocks
    Given a map in the Map Editor
    When I select, move, lift, turn, place, or delete blocks
    Then the map updates with footprints checked against bounds and other blocks
    And I can undo, redo, and Save as with a new UID, name, and author
