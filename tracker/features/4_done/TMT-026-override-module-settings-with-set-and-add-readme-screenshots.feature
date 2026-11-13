# id: TMT-026
# type: feature
# status: done

Feature: Override module settings with --set and add README screenshots

  Landed in b06db87.

  Scenario: Override a setting
    Given a saved module setting
    When I launch with --set module.setting=value
    Then that value applies for this run only
