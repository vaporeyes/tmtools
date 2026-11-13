# id: TMT-004
# type: feature
# status: done

Feature: Sector splits and the Run Report sector table

  Sectors end at each checkpoint and at splits placed on the Trajectory Map.
  The Run Report times every sector per run, with F1-style colors.
  Landed in 92db940, 9c199ac.

  Scenario: Compare sector times
    Given several runs on the same map
    When I open the Run Report
    Then each sector shows every run's time
    And the fastest is purple, faster or slower than the focused run green or yellow
    And the bests add up to a theoretical best

  Scenario: Place a split
    Given Place splits mode on the Trajectory Map
    When I click the focused line
    Then a sector boundary is added there
