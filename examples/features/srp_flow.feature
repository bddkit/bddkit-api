@demo @srp
Feature: the four SRP steps

  # Smocker answers with a fixed salt and a fixed server value, so this
  # scenario shows how the steps chain and what they leave in variables, and
  # checks no proof. The round trip with a server that verifies the client
  # proof is tests/api/features/srp_login.feature.

  Scenario: register a verifier, then log in
    When I generate an SRP verifier for "user@example.test" with password "secret" as "reg"
    And the request body is:
      """
      {"identity": "user@example.test", "salt": "<<reg_salt>>", "verifier": "<<reg_verifier>>"}
      """
    And I request "/srp/register" using HTTP POST
    Then the response code is 200

    When I start an SRP login as "srp"
    And the request body is:
      """
      {"identity": "user@example.test"}
      """
    And I request "/srp/step1" using HTTP POST
    Then the response code is 200
    And extract "salt" from JSON as "serverSalt"
    And extract "b" from JSON as "serverB"

    When I complete SRP login "srp" for "user@example.test" with password "secret" salt "<<serverSalt>>" and "<<serverB>>"
    And the request body is:
      """
      {"identity": "user@example.test", "a": "<<srp_A>>", "m1": "<<srp_M1>>"}
      """
    And I request "/srp/step2" using HTTP POST
    Then the response code is 200

  Scenario: a verifier computed with a known salt
    When I generate an SRP verifier for "user@example.test" with password "secret" and salt "73616c74" as "fixed"
    Then variable "fixed_salt" should be equal to "73616c74"
