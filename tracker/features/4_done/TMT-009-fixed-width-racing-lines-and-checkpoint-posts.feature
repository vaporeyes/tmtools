# id: TMT-009
# type: feature
# status: done

Feature: Fixed-width racing lines and checkpoint posts

  Racing lines are widened in screen space so they stay a few pixels wide at any distance.
  Landed in 3c02de0.

  Scenario: Readable lines at distance
    Given the textured Replay Viewer
    When I zoom out
    Then racing lines keep a constant pixel width
    And yellow posts mark the focused run's checkpoints
