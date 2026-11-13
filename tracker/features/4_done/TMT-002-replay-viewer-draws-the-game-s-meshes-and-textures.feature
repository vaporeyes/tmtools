# id: TMT-002
# type: feature
# status: done

Feature: Replay Viewer draws the game's meshes and textures

  With an asset export set, the map and cars render through wgpu as the web viewer does:
  block placement, lighting moods, animated wheels, specular highlights, and normal maps.
  Landed in 171e1de, 3871f9f, e8e6ff9.

  Scenario: View a replay with game assets
    Given an asset export folder is set
    When I open a replay in the Replay Viewer
    Then the map and cars are drawn with the game's meshes and textures
    And the wheels spin, steer, and ride the suspension

  Scenario: View a replay without assets
    Given no asset export folder is set
    When I open a replay in the Replay Viewer
    Then it falls back to the wireframe view
