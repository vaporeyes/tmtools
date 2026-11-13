# id: TMT-013
# type: feature
# status: done

Feature: Open replays from a replay service library

  A Library window lists and downloads replays from a gbx-tools-3d-node service.
  Landed in e97db10.

  Scenario: Open a library replay
    Given a replay service URL
    When I search the Library and open a replay
    Then it downloads into the cache folder and reopens with the session
