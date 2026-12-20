@demo @body
Feature: assertions over the body of a response

  Scenario: a JSON node that holds null, and one that is missing
    When I request "/profile" using HTTP GET
    Then the response code is 200
    And the JSON node "nickname" should be null
    And the JSON node "name" should not be null
    # A null value still counts as existing.
    And the JSON node "nickname" should exist
    And the JSON node "age" should not exist
    And the JSON node "bio" should not contain "second program"

  Scenario: a body that does not contain a JSON subset
    When I request "/profile" using HTTP GET
    Then the response body does not contain JSON:
      """
      {"name": "Grace Hopper"}
      """

  Scenario: a body with nothing in it
    When I request "/no-content" using HTTP GET
    Then the response code is 204
    And the response body should be empty

  Scenario: the raw body against a regular expression
    When I request "/health" using HTTP GET
    Then the response body matches "^O.$"
    And the response body does not match "^FAIL"

  Scenario: elements of an HTML body, by CSS selector
    When I request "/posts/1.html" using HTTP GET
    Then the response body has element "h1#title"
    And the response body has element "h1#title" with text "sunt aut facere repellat provident"
    And the response body does not have element "h2"
    And extract "h1#title" from response body as "heading"
    And variable "heading" should be equal to "sunt aut facere repellat provident"

  Scenario: elements of an XML body, by XPath
    When I request "/posts/1.xml" using HTTP GET
    Then the response body has element "//post/title"
    And extract "//post/title" from response body as "xmlTitle"
    And variable "xmlTitle" should be equal to "sunt aut facere repellat provident"
