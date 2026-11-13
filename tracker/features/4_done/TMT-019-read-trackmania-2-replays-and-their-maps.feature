# id: TMT-019
# type: feature
# status: done

Feature: Read TrackMania 2 replays and their maps

  Ported from gbx-tools-3d-node: TM2 ghosts, samples, validation inputs, and map block extras.
  Landed in b8ff04e, 90b29a9.

  Scenario: Open a TM2 replay
    Given a TrackMania 2 replay
    When I open it
    Then its runs load and Stadium maps line up with TMF's floor
    And tmedit writes TM2 maps back byte for byte
