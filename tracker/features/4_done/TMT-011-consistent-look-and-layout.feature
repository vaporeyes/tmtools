# id: TMT-011
# type: feature
# status: done

Feature: Consistent look and layout

  A dark theme with a finish-line yellow accent and shared toolbar, heading, and icon widgets.
  Landed in 7d7881f.

  Scenario: Unified styling
    Given any module
    When I open its tab
    Then it uses the shared dark theme and toolbar strip
    And playback has icon buttons and a timeline marking checkpoints
