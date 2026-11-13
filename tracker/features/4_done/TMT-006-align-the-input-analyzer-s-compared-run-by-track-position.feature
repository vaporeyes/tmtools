# id: TMT-006
# type: feature
# status: done

Feature: Align the Input Analyzer's compared run by track position

  A time warp built from the gap at each sample lines both drivers' inputs up by corner.
  Landed in 93da190.

  Scenario: Align by position
    Given a compared run in the Input Analyzer
    When I enable Align by track position
    Then its inputs are drawn where its car was on the track rather than at its race time
