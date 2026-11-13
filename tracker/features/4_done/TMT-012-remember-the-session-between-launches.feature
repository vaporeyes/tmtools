# id: TMT-012
# type: feature
# status: done

Feature: Remember the session between launches

  Open replays, focus, hidden runs, splits, playback state, active tab, and module settings persist.
  Landed in 335abdd.

  Scenario: Restore a session
    Given I had replays open and settings changed
    When I relaunch tmtools without arguments
    Then the same session is restored

  Scenario: Command-line files win
    Given a saved session
    When I launch with files on the command line
    Then those files open instead
