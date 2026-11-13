# id: TMT-010
# type: feature
# status: done

Feature: Gray see-through ghost cars

  Cars of runs that aren't followed draw as faded gray ghosts, as the web viewer does.
  Landed in 88ceca2.

  Scenario: Show ghosts
    Given several runs in the Replay Viewer
    When I follow one run
    Then the others draw as gray see-through ghosts
    And the toolbar toggles ghosts and sets their opacity
