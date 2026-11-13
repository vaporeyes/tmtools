# id: TMT-027
# type: feature
# status: done

Feature: Read TM2020 ghost files

  A .Ghost.Gbx opens as one ghost with no map, including version 11's columnar delta encoding.
  Landed in 1271219.

  Scenario: Open a TM2020 ghost
    Given a TM2020 .Ghost.Gbx
    When I open it
    Then its car states and steering, gas, brake, and respawn inputs load
    And the Replay Viewer draws it with TMF's Stadium car
