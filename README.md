# bddkit-api

A bddkit plugin that sends HTTP requests and asserts on the responses, with Hawk signing, SRP and multipart, as a resource group.

It serves two groups, `api` and `srp`:

```yaml
resources:
  api:
    main:
      base_url: https://api.example.com
      timeout_secs: 20
      default_headers:
        Authorization: Bearer ${API_TOKEN}
  srp:
    main:
      variant: hex-string
```

`bddkit resource fields --config <suite>` lists every key of the groups the suite declares, and `bddkit doctor --live` sends one GET at each `base_url`.

## Steps

`bddkit steps list api --config <suite>` and `bddkit steps list srp --config <suite>` print every step the two groups add; `--filter <text>` narrows the list and `-v` adds a line of description under each step. They cover building a request (headers, query, body, form, `I attach the file`), sending it, the response assertions (status, headers, JSON, XML and HTML bodies, with the eventual forms that poll), reading the response (`extract … from JSON`, `from cookies`, `from response header`, `Print response …`), signing the next request with Hawk, and the four SRP steps.

### Request building

- `the "<name>" request header is "<value>"` sets a header and replaces any earlier value of that name. `I add "<value>" to the "<name>" request header` keeps the earlier values and sends the header once more, so the request carries both.
- `the request body is:` sends the doc string as written, blank lines included, without the line break after the opening `"""` and the one before the closing `"""`. A Hawk signature hashes the same bytes. In a macro, a YAML `|` block keeps its final newline, unless it also starts with a blank line: then both come off. `|-` drops the final newline.
- `the request body is empty` removes the body, the form and the attached files of the next request.
- `I sign the next request with Hawk id "<id>" and key "<key>"` signs the next request, and every replay of it under an eventual assertion, with a fresh nonce and timestamp. The key is a `secret` parameter. A request with a form or multipart body is refused.

### Response body assertions

- `the response body should be empty` passes when the body is empty or holds only whitespace. `the response body matches "<pattern>"` and `does not match "<pattern>"` apply a regular expression to the raw body, whatever its content type.
- `the response body does not contain JSON:` is `contains` inverted: it passes when the doc string is not a subset of the body, by the same loose matching.
- `the JSON node "<path>" should not exist` passes when the path selects no node, and a node holding null still exists. `should be null` and `should not be null` need exactly one node and fail when there is none. `should not contain "<substring>"` is about a string node: a missing node passes, and a node of another type fails with class `assertion` without a retry.
- `the response body has element "<selector>"`, `… with text "<text>"` and `does not have element "<selector>"` read an HTML body with a CSS selector and an XML body with an XPath. `with text` compares the text of the matched elements, joined by newlines when there are several, with the expected value, exactly. `extract "<selector>" from response body as "<name>"` stores that same text in a variable.

### SRP

Four steps, in the `srp` group: `I generate an SRP verifier for "<user>" with password "<password>" as "<prefix>"` (with `and salt "<salt>"` to fix the salt), `I start an SRP login as "<prefix>"` and `I complete SRP login "<prefix>" for "<user>" with password "<password>" salt "<salt>" and "<server value>"`. They write `<prefix>_salt`, `<prefix>_verifier`, `<prefix>_A`, `<prefix>_M1`, `<prefix>_M2` and the private `<prefix>_a` and `<prefix>_sessionKey`, which are masked. Between them the scenario sends the requests to the server with the `api` steps. `examples/features/srp_flow.feature` shows the chain.

### Uploading a file

`I attach the file "<path>" to the request as "<name>"` adds a file part to the request being built; with the form-parameters step the request goes out as `multipart/form-data`, the parameters as its text parts. With no attachment, form parameters stay URL-encoded.

```gherkin
Given the request form parameters are:
  | name     | value                                   |
  | metadata | {"idDocType":"ID_CARD","country":"DEU"} |
And I attach the file "fixtures/id_front.png" to the request as "content"
When I request "/applicants/<<applicantId>>/documents" using HTTP POST
```

The path is relative to the feature file the step is written in, and `<<variables>>` work in the path and the part name. Attach more than once to send several files, under one part name or several. The part's content type comes from the file extension, `application/octet-stream` when unknown. The multipart `Content-Type` replaces any set by `default_headers` or a header step. A literal path that does not exist stops `bddkit run` before the first request (exit 2); a path holding a `<<variable>>` fails at the step. The file is read when the step runs, so a retried assertion replays the same content, and a failure dump lists each part's name, file name, type and size, never its bytes. Hawk signing of a multipart request is refused. The whole file is held in memory.

### JSON paths

Every step that takes `"<path>"` for the response body reads it with the path grammar of [bddkit-crate-json](https://github.com/bddkit/bddkit-crate-json#paths). The core's variable steps move to the same grammar in bddkit#348. A path is keys and indexes (`a.b[0].c`, `[-1]` counts from the end), and a bracket may hold a filter, `[currency=usd]`, with `=`, `!=`, `<`, `<=`, `>` and `>=`. A filter picks elements by content, so a test does not depend on the order an API returns them in. Conversion functions compare typed values (`[decimal(amount) > 100]`, `[date(createdAt) = '2026-12-01']`), `[a=1][b=2]` narrows a selection, and `#` counts what stands before it: the length of the array after a key, the number of matches after a filter. A trailing `#` is allowed in the count steps and in `extract` (`extract "accounts[currency=usd].#" from JSON as "n"` stores `0` when nothing matches), and inside a filter (`orders[items.# > 2]`). A key literally named `#` is written `['#']`; `a.#` used to read that key and now counts. `#` counts only as a whole segment, so a key that ends in it, such as `c#`, is read as before. The crate README holds the whole grammar, the comparison rules and the error messages.

The steps use the nodes a path selects in two ways:

- `the JSON node "<path>" should exist` wants at least one node and `should not exist` wants none. `the JSON node "accounts[currency != eur]" should not exist` says every account is in euros.
- `extract … from JSON as …` (and `global`), `should be null`, `should not be null`, `should not contain` and `Print response body as` want exactly one node. No node keeps today's outcome: a failure, except for `should not contain`, which passes. Several fail with the crate's message, for example `2 elements of accounts match currency=eur; narrow the filter or use an index`.

Three steps count, by the rule of `#`, and answer `not_yet`, so they work under `I expect the next assertion to pass within …`:

```gherkin
Then the JSON node "accounts[currency=usd]" should have 1 elements
And the JSON node "accounts[currency=eur]" should have at least 2 elements
And the JSON node "accounts" should have at most 10 elements
```

A path that is malformed, or a filter that compares a string with a number, is an `input` failure and never a pass, `should not exist` included. A literal path is parsed before the first request, so a typo stops `bddkit run` with exit 2; a path holding a `<<variable>>` is parsed when the step runs. `Print response body as` is not parsed ahead, because for an XML or HTML body its argument is a CSS selector or an XPath.

## Config

Keys of an `api` resource:

| Key | Type | Default | Meaning |
|---|---|---|---|
| `base_url` | string | required | root URL every request is resolved against; `http://` or `https://` with a host |
| `timeout_secs` | whole number above 0 | `20` | timeout of one request, in seconds |
| `default_headers` | map of strings | none | headers sent with every request until a scenario replaces them |
| `sensitive_headers` | list of strings | none | header names masked in addition to `authorization`, `cookie` and `set-cookie` |
| `sensitive_headers_only` | list of strings | none | header names masked instead of those three; `[]` masks none. Setting it together with `sensitive_headers` is an error |
| `options` | map | none | `polling.timeout_secs` and `polling.interval_ms` for the eventual assertions sent to this API; unset, the suite's `options.polling` applies |

Keys of an `srp` resource:

| Key | Type | Default | Meaning |
|---|---|---|---|
| `variant` | string | required | `hex-string` or `rfc5054` |
| `prime` | string or number | the RFC 5054 4096-bit group | group prime, in hexadecimal |
| `generator` | string or number | `5` | generator, in decimal |
| `hash` | string | `sha-256` | `sha-1`, `sha-256` or `sha-512` |
| `options` | map | none | `polling.timeout_secs` and `polling.interval_ms`, as for `api` |

A scenario reaches any API by name with `I use "<name>" api`; the one instance, or `default_api` when there are several, is current at the start of every scenario.

## Failure classes

A failed step carries one of four classes, shown in the failure dump and the reports. A fault inside the plugin itself (an unknown step or instance, a malformed request) shows as `plugin`; a scenario should not reach it.

| Class | When |
|---|---|
| `input` | The step cannot run as written: an invalid header name or URL, an attachment that cannot be read; a malformed JSON path, CSS selector, XPath or regular expression; a Hawk or SRP argument that is not valid; `Print response body as` with a path that selects several nodes; or a Hawk request with a form or multipart body. Retrying cannot help. |
| `transport` | The request got no answer: the connection failed, was refused or timed out. Under an eventual assertion a service that stayed down ends the wait with this class. |
| `assertion` | The service answered and the answer is not the expected one: a status, header, body or node that differs, a path that selects several nodes where one is needed, or a value that a read step finds missing. Under an eventual assertion it is retried until the time runs out. |
| `unclassified` | The host failed: the system clock or the system entropy, which Hawk and SRP read. No scenario is expected to produce it. |

## Privacy

The plugin sends the real values and says which of them are sensitive; bddkit hides them everywhere it prints or writes about a run (see the Privacy section of the bddkit README for the filter, `privacy.*` and `--reveal`). What concerns HTTP:

- **Headers.** `authorization`, `cookie` and `set-cookie` are masked by default: the header keeps its name and shows `***`, and the usable part of the value — the credential after `Bearer `, each cookie value — is hidden wherever it appears afterwards. Add `sensitive_headers: [x-api-key]` to an API resource to mask more, or `sensitive_headers_only: [x-api-key]` to replace the defaults (`[]` masks no header at all). A `default_headers` value under a sensitive name is masked from startup.
- **Fields.** A JSON key, form field or query parameter is sensitive when `password`, `secret` or `token` is one of its words, split on `_`, `-` and lower-to-upper case: `access_token`, `accessToken` and `refresh-token` are, `tokenizer` is not. The value is hidden where it stands, in the request and in the response, and the text around it is left as it was. A string of at least `min_length` characters joins the set of secrets; a number is hidden where it stands and never joins. The response of every request is registered whatever its status, so a token in a login answer is masked in the failure dump of that very step.
- **Hawk and SRP.** The Hawk key and the SRP password are `secret` parameters; the SRP steps also register their private `<prefix>_a` and `<prefix>_sessionKey`.
- **Limits.** A secret in a body that is not JSON, or under a name no field word matches, stays visible until a later step saves it into a sensitive variable. A short value is hidden by position only. A multipart text part, the message of an assertion that quotes a body and `Print response body as "<path>"` hide a short value only by value, so only when it is long enough. A transport error leaves the URL's query and credentials out.

## Tests

The tests drive a real `bddkit` binary, `v0.6.0` or newer:

```sh
BDDKIT_BIN=/path/to/bddkit cargo test
```

Without `BDDKIT_BIN` the end-to-end tests skip locally and fail under `CI`.
