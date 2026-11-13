# id: TMT-044
# type: feature
# status: started

Feature: Run Compare module

  Stacked input lanes for every run on one map against a reference run, aligned by race time
  or track position, plus a table of checkpoint deltas and per-channel hold statistics.
  Not yet committed.

  Scenario: Compare runs on one map
    Given several runs on the focused run's map
    When I open Run Compare
    Then each run has an input lane against the reference run
    And clicking a run's name makes it the reference

  Scenario: Checkpoint deltas
    Given a reference run
    When I view the table
    Then each run shows its checkpoint deltas and hold statistics

# Subtasks
- [x] runcompare crate with compare and module
- [x] Register the module in tmtools-app
- [x] README section
- [ ] Commit the work
