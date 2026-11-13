# id: TMT-025
# type: feature
# status: done

Feature: Color the racing line by the driver's pedals

  Like a driving-line assist: green on gas, red braking, white coasting, split at exact ticks.
  Landed in 07d37bc.

  Scenario: Pedal colors
    Given a followed run in the Replay Viewer
    When Pedal colors is on
    Then its line is colored by gas, brake, and coasting
