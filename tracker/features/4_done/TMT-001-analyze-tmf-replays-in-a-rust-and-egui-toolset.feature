# id: TMT-001
# type: feature
# status: done

Feature: Analyze TMF replays in a Rust and egui toolset

  An eframe shell hosts analysis modules in a tab bar sharing the loaded runs,
  the focused run, and one playback clock. Includes the gbx and tmreplay parsers,
  Input Analyzer, Telemetry Graphs, Trajectory Map, wireframe Replay Viewer,
  Gbx Inspector, and the tmassets asset export reader.
  Landed in af58714.

  Scenario: Open a TMF replay
    Given a TMF replay file
    When I open it in tmtools
    Then every module shows its runs on one shared playback clock

  Scenario: Inspect a Gbx file
    Given any Gbx file
    When I open the Gbx Inspector
    Then I see its header, chunk tree, and hex view
