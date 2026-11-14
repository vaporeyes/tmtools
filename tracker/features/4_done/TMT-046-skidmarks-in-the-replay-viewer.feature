# id: TMT-046
# type: feature
# status: done


Feature: Skidmarks in the Replay Viewer

  Samples record per wheel whether it is sliding and on the ground (Sample::sliding and
  grounded, FL FR RR RL). Draw dark tire marks on the track surface where each wheel slid
  while grounded, from the start of the run up to the playhead, so speed slides and
  drifts are visible in 3D as they are in the game.

  Scenario: Marks appear behind sliding wheels
    Given a run in the textured Replay Viewer
    When playback passes a stretch where wheels slide on the ground
    Then a dark mark is laid under each sliding wheel along its path
    And no mark is laid where the wheel is in the air or gripping

  Scenario: Marks follow the playhead
    Given marks drawn up to the playhead
    When I seek backward
    Then marks after the new playhead disappear

  Scenario: Toggle and runs
    Given several runs on the map
    When I open the toolbar
    Then Skidmarks turns marks on and off
    And marks are drawn for every visible run, fainter for runs other than the followed one

# Subtasks
- [x] tmreplay::slides: per-wheel slide segments (start, end sample) from sliding and grounded masks
- [x] Wheel contact points per sample from the posed wheel nodes
- [x] Mark geometry: quads on the ground under each wheel, blended, depth-tested, drawn after road surfaces
- [x] Wireframe view fallback: thin light lines, as dark ones vanish on its dark background
- [x] Toolbar toggle saved with module settings
