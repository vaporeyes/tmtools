# id: TMT-016
# type: feature
# status: done

Feature: Select all and Select none in the run list

  Landed in 89f16b1.

  Scenario: Bulk visibility
    Given several loaded runs
    When I click Select all or Select none
    Then every run is shown or hidden
