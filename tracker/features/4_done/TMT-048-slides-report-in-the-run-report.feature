# id: TMT-048
# type: feature
# status: done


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
- [x] tmreplay::slides::slides merges sliding samples (any wheel, grips under 0.25 s) into slides
- [x] Slip angle from velocity against the car's heading (from TMT-049)
- [x] Table with sorting and click-to-seek
- [x] Include slides in the Run Report export (Slides CSV)
