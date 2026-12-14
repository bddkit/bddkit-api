@demo @json
Feature: picking and counting JSON elements by content

  # /accounts returns three accounts, two eur and one usd, in a fixed order the
  # steps below do not rely on.

  Scenario: pick an element by a field instead of by position
    When I request "/accounts" using HTTP GET
    Then the response code is 200
    And the JSON node "accounts[currency=usd]" should have 1 elements
    And extract "accounts[currency=usd].id" from JSON as "accountUsd"
    And variable "accountUsd" should be equal to "acc-usd-1"

  Scenario: count the matches
    When I request "/accounts" using HTTP GET
    Then the JSON node "accounts" should have 3 elements
    And the JSON node "accounts[currency=eur]" should have at least 2 elements
    And the JSON node "accounts[currency=eur]" should have at most 2 elements

  Scenario: none match
    When I request "/accounts" using HTTP GET
    Then the JSON node "accounts[currency=gbp]" should not exist
    # Every account that is not in euros: there is one, so this holds.
    And the JSON node "accounts[currency!=eur]" should exist
