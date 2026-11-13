# id: TMT-005
# type: feature
# status: done

Feature: Color the racing line by time gained and lost

  The Trajectory Map's Color by setting compares the focused line against another run.
  Landed in 7d51c0f.

  Scenario: Color by time delta
    Given two visible runs on the same map
    When I color the focused line by time against the other run
    Then stretches where it gains are green and where it loses are red
    And hovering shows the gap and its trend
