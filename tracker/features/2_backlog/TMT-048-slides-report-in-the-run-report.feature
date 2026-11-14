# id: TMT-048
# type: feature
# status: backlog


Feature: Slides report in the Run Report

  A table of the focused run's slides, so speed slides can be measured: did a slide gain
  or lose speed against just driving straight.

  Scenario: List slides
    Given a focused run
    When I open the Run Report
    Then each slide lists its start time, length, wheels, entry and exit speed, speed change,
    And its peak slip angle
    And rows that gained speed are marked as speed slides

  Scenario: Jump to a slide
    Given the slides table
    When I click a row
    Then playback seeks to the slide's start

  Scenario: Compare against another run
    Given another run on the same map
    When I view a slide
    Then the table shows the time gained or lost against that run over the slide

# Subtasks
- [ ] Reuse tmreplay::slides from TMT-046, merging per-wheel segments into slides
- [ ] Slip angle from velocity against the car's heading
- [ ] Table with sorting and click-to-seek
- [ ] Include slides in the Run Report export
