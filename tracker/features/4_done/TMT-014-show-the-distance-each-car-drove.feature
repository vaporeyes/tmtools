# id: TMT-014
# type: feature
# status: done

Feature: Show the distance each car drove

  Distance is the path length between samples, leaving out respawn teleports.
  Landed in 727e243.

  Scenario: Distance stats
    Given visible runs
    When I open the Run Report
    Then a Runs table shows each run's time, distance, average and top speed
    And the Replay Viewer shows the distance driven so far
