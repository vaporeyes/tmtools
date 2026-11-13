# id: TMT-007
# type: feature
# status: done

Feature: Braking and turns report

  Braking zones and turns are found from the tick-exact inputs of the focused run.
  Landed in 07f84b5.

  Scenario: Review braking and turns
    Given a focused run
    When I open the Run Report
    Then each braking zone and turn lists its length, entry, slowest, and exit speeds
    And clicking a row jumps to that event
