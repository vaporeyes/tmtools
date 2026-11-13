# id: TMT-018
# type: feature
# status: done

Feature: Read Nations ESWC replays and edit their maps

  Supports the older ghost, sample, and input chunks and map chunks under older class IDs.
  Landed in 5d0cb67.

  Scenario: Open a Nations replay
    Given a Nations ESWC replay
    When I open it
    Then its ghosts, samples, and inputs load
    And its map can be edited and saved
