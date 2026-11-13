# id: TMT-021
# type: feature
# status: done

Feature: Show the next input change in the Input Analyzer

  A red NEXT strip names the focused run's next input change after the playhead.
  Landed in eb5b4e9.

  Scenario: Next input
    Given a playhead position
    When I look under the piano roll
    Then I see e.g. RELEASE BRAKE in 0.05 s with its tick count
