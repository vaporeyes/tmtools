# id: TMT-023
# type: feature
# status: done

Feature: Generate Stadium platform and tech maps from real driving

  tmgen learns block connections from library runs and chains them with a seeded search.
  The tech style adds speedups, floor holes, and pillar columns.
  Landed in caa655e, 3864a96, b4e8314.

  Scenario: Generate a track
    Given a seed and style
    When I run tmgen or the Map Editor's Generate menu
    Then I get a Stadium map from start to finish with spaced checkpoints
    And nothing overlaps

  Scenario: Tech profile
    Given the platform/tech style
    When I generate 100 seeds
    Then every seed finds a track with speedups, holes, and pillars as requested
