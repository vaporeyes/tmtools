# id: TMT-020
# type: feature
# status: done

Feature: Plot telemetry against distance driven

  Telemetry Graphs gets a Time / Distance axis switch.
  Landed in 9ff807b.

  Scenario: Distance axis
    Given several runs in Telemetry Graphs
    When I switch the axis to Distance
    Then runs line up by track position
    And clicking seeks to the matching time
