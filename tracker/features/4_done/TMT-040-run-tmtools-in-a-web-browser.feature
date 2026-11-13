# id: TMT-040
# type: feature
# status: done

Feature: Run TMTools in a web browser

  tmtools-app builds for wasm32 with Trunk and draws with WebGPU or WebGL.
  Game assets are fetched from api/ next to the page; a Trunk hook links the export into each build.
  Landed in aa410e8, fd8604e, fa768b8.

  Scenario: Analyze a replay in the browser
    Given the web build
    When I open or drop a replay
    Then every tab works on it

  Scenario: Textured view in the browser
    Given an asset export hosted next to the page
    When I open a replay
    Then the Replay Viewer draws it with game assets
