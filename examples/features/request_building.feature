@demo @request
Feature: building a request

  Scenario: a header with two values
    Given the "X-Tag" request header is "first"
    And I add "second" to the "X-Tag" request header
    When I request "/tags" using HTTP GET
    Then the response code is 200
    # The mock counts the values the header arrived with.
    And the response body contains JSON:
      """
      {"tags": 2}
      """

  Scenario: a body removed before the request is sent
    Given the request body is:
      """
      {"title": "draft"}
      """
    And the request body is empty
    When I request "/body-size" using HTTP POST
    Then the response code is 200
    # The mock counts the bytes of the body it received.
    And the response body contains JSON:
      """
      {"bytes": 0}
      """

  Scenario: a request signed with Hawk
    Given I sign the next request with Hawk id "demo-id" and key "demo-key"
    When I request "/hawk" using HTTP GET
    Then the response code is 200
    And the JSON node "signed" should exist
