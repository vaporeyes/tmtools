# id: TMT-047
# type: feature
# status: backlog


Feature: Skidmarks on the Trajectory Map

  Show where the car slid on the 2D map, so slides can be compared between runs at a glance.

  Scenario: Slides on the racing line
    Given the Trajectory Map with Skidmarks on
    When a run slides through a corner
    Then dark marks for each sliding wheel are drawn beside its line
    And hovering a mark shows the slide's length, speed in and out, and wheels

  Scenario: Compare slides
    Given two runs on the same map
    When both slide in the same corner
    Then I can see where each slide starts and ends

# Subtasks
- [ ] Reuse tmreplay::slides from TMT-046
- [ ] Offset marks by wheel position from the car's heading
- [ ] Toggle saved with module settings
