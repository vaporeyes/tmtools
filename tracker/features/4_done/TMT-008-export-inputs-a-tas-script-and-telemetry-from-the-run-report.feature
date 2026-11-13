# id: TMT-008
# type: feature
# status: done

Feature: Export inputs a TAS script and telemetry from the Run Report

  Saves input events as CSV, inputs as a TMInterface-style script, and samples as telemetry CSV.
  Landed in 79ee612.

  Scenario: Export a run
    Given a focused run
    When I export from the Run Report
    Then I get input CSV, a TAS script, and telemetry CSV named from the map and player
