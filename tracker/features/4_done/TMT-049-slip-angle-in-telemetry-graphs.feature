# id: TMT-049
# type: feature
# status: done


Feature: Slip angle in Telemetry Graphs

  The angle between where the car points and where it travels is the core measure of a
  speed slide. Plot it alongside speed so the angle that gains speed can be found.

  Scenario: Plot slip angle
    Given Telemetry Graphs
    When I add the Slip angle graph
    Then each run's slip angle in degrees is plotted on the shared axis
    And it works on both the Time and Distance axes

  Scenario: Hover
    Given the Slip angle graph
    When I hover a point
    Then I see the angle, speed, and which wheels are sliding

# Subtasks
- [x] tmreplay: slip angle per sample from velocity and rotation
- [x] Slip angle graph, zero below 10 km/h across the car's floor so standing still or falling is not noise
