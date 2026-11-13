# id: TMT-015
# type: feature
# status: done

Feature: Write map files with a Gbx writer and tmedit

  The gbx crate writes files; tmedit edits a map's block chunk and writes it back byte for byte.
  Edits can add block types, drop MediaTracker clips, and set the author.
  Landed in 1dfc782, f4a7e01.

  Scenario: Round-trip a map
    Given an embedded map
    When tmedit re-encodes it unchanged
    Then the output matches the input byte for byte

  Scenario: Edit a map
    Given a map
    When I add, rotate, or move blocks and set the author
    Then the written map opens in the game editor
