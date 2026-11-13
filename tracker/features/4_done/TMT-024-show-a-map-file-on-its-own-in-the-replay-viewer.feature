# id: TMT-024
# type: feature
# status: done

Feature: Show a map file on its own in the Replay Viewer

  Landed in 11091fe.

  Scenario: View a map without a replay
    Given only a map file is loaded
    When I open the Replay Viewer
    Then it draws the map from an orbiting camera
    And cars and racing lines appear only when a run is loaded
