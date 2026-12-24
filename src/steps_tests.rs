use super::*;

#[test]
fn every_listed_step_has_an_index_and_the_next_one_has_none() {
    let listed: Vec<Value> = serde_json::from_str(&list_json()).expect("JSON");
    assert_eq!(listed.len(), ALL.len());
    assert!(Step::from_index(u32::try_from(ALL.len()).expect("small")).is_none());
    for (index, spec) in listed.iter().enumerate() {
        let step = Step::from_index(u32::try_from(index).expect("small")).expect("step");
        assert_eq!(spec["expression"], step.spec()["expression"]);
    }
}

#[test]
fn exactly_these_assertions_are_negative() {
    let listed: Vec<Value> = serde_json::from_str(&list_json()).expect("JSON");
    let mut negative = Vec::new();
    for spec in &listed {
        if spec["negative"] == json!(true) {
            assert_eq!(spec["kind"], "assertion", "{spec}");
            negative.push(spec["expression"].as_str().expect("expression"));
        } else {
            assert!(
                spec["negative"].is_null() || spec["negative"] == json!(false),
                "{spec}"
            );
        }
    }
    assert_eq!(
        negative,
        [
            r#"the "{name}" response header does not contain "{text:any}""#,
            r#"the "{name}" response header does not match "{pattern:any}""#,
            r#"the JSON node "{path}" should not exist"#,
            "the response body does not contain JSON:",
            r#"the JSON node "{path}" should not contain "{substring}""#,
            "the response body should be empty",
            r#"the response body does not contain "{text}""#,
            r#"the response body does not match "{pattern}""#,
            r#"the response body does not have element "{selector}""#,
        ]
    );
}

#[test]
fn failed_send_leaves_no_stale_exchange() {
    let api =
        crate::config::Api::parse(&json!({"base_url": "http://127.0.0.1:1/"})).expect("valid");
    let mut state = State::new(std::collections::BTreeMap::from([(
        "main".to_string(),
        crate::state::Instance::Api(std::sync::Arc::new(api)),
    )]));
    state.begin("main").expect("ok");
    let (recipe, _) = state.begin_send("GET", "/p").expect("ok");
    state.recipe = Some(recipe);
    state.exchange = Some(crate::state::Exchange {
        method: "GET".into(),
        url: "http://earlier/".into(),
        request_headers: Vec::new(),
        request_body: None,
        request_form: crate::state::BodyForm::Raw,
        status: 200,
        response_headers: Vec::new(),
        response_body: String::new(),
        duration_us: 0,
        api: "main".into(),
        sensitive_headers: Vec::new(),
    });
    let call = Call::parse(&json!({"args": ["/p", "BAD METHOD"]}));
    let reply = run(Step::RequestUsing, &mut state, &call);
    assert!(reply.json().contains("\"fatal\""));
    assert!(state.recipe.is_none() && state.exchange.is_none());
}

fn state_with_a_request_to(base: &str) -> State {
    let api = crate::config::Api::parse(&json!({"base_url": base})).expect("valid");
    let mut state = State::new(std::collections::BTreeMap::from([(
        "main".to_string(),
        crate::state::Instance::Api(std::sync::Arc::new(api)),
    )]));
    state.begin("main").expect("ok");
    let (recipe, _) = state.begin_send("GET", "/p").expect("ok");
    state.recipe = Some(recipe);
    state
}

fn reply_of(step: Step, state: &mut State, request: &Value) -> Value {
    serde_json::from_str(&run(step, state, &Call::parse(request)).json()).expect("JSON")
}

#[test]
fn a_replay_that_cannot_connect_is_not_yet_transport_and_keeps_the_recipe() {
    let mut state = state_with_a_request_to("http://127.0.0.1:1/");
    let v = reply_of(
        Step::ResponseCode,
        &mut state,
        &json!({"args": ["200"], "attempt": 2}),
    );
    assert_eq!(v["status"], "not_yet");
    assert_eq!(v["class"], "transport");
    assert_eq!(v["options_instance"], "main");
    assert!(state.exchange.is_none() && state.recipe.is_some());
}

#[test]
fn nothing_sent_is_fatal_input_with_the_text_of_the_attempt() {
    let mut state = state_with_a_request_to("http://127.0.0.1:1/");
    state.recipe = None;
    for (attempt, text) in [
        (1, "no request has been sent yet"),
        (2, "request has not been sent"),
    ] {
        let v = reply_of(
            Step::ResponseCode,
            &mut state,
            &json!({"args": ["200"], "attempt": attempt}),
        );
        assert_eq!(
            (v["status"].as_str(), v["class"].as_str()),
            (Some("fatal"), Some("input"))
        );
        assert_eq!(v["error"], text);
    }
}

#[test]
fn a_mismatch_may_change_and_one_that_cannot_is_fatal_assertion() {
    let mut state = state_with_a_request_to("http://127.0.0.1:1/");
    state.exchange = Some(crate::state::Exchange {
        method: "GET".into(),
        url: "http://earlier/".into(),
        request_headers: Vec::new(),
        request_body: None,
        request_form: crate::state::BodyForm::Raw,
        status: 404,
        response_headers: Vec::new(),
        response_body: r#"{"n": 1}"#.into(),
        duration_us: 0,
        api: "main".into(),
        sensitive_headers: Vec::new(),
    });
    let v = reply_of(Step::ResponseCode, &mut state, &json!({"args": ["200"]}));
    assert_eq!(
        (v["status"].as_str(), v["class"].as_str()),
        (Some("not_yet"), Some("assertion"))
    );
    assert_eq!(v["options_instance"], "main");
    assert!(v["diagnostics"].as_array().is_some_and(Vec::is_empty));
    let v = reply_of(
        Step::JsonNodeNotContainsSubstring,
        &mut state,
        &json!({"args": ["n", "1"]}),
    );
    assert_eq!(
        (v["status"].as_str(), v["class"].as_str()),
        (Some("fatal"), Some("assertion"))
    );
}

#[test]
fn a_replay_that_cannot_connect_keeps_what_the_request_registered() {
    let mut state = state_with_a_request_to("http://127.0.0.1:1/");
    if let Some(recipe) = state.recipe.as_mut() {
        recipe
            .headers
            .push(("Authorization".into(), "Bearer abc1234".into()));
        recipe.body = Some(r#"{"token":"t"}"#.into());
    }
    let v = reply_of(
        Step::ResponseCode,
        &mut state,
        &json!({"args": ["200"], "attempt": 2}),
    );
    assert!(v["secrets"].to_string().contains("abc1234"), "{v}");
    assert!(v["scan"].to_string().contains(r#"\"token\""#), "{v}");
}

#[test]
fn a_step_that_sends_writes_the_response_and_one_that_builds_writes_the_request() {
    let listed: Vec<Value> = serde_json::from_str(&list_json()).expect("JSON");
    for spec in &listed {
        let text = spec["expression"].as_str().expect("expression");
        let writes = &spec["writes"];
        if text.starts_with("I request") {
            assert_eq!(writes, &json!(["response"]), "{text}");
        } else if spec["reads"] == json!(["response"]) {
            // An extract or a print reads the response and builds nothing.
            assert!(writes.is_null(), "{text}");
        } else if spec["group"] == "srp" {
            assert!(writes.is_null(), "{text}");
            assert_eq!(spec["sets_vars"], json!(["{prefix}_*"]), "{text}");
        } else if spec["kind"] == "action" {
            assert_eq!(writes, &json!(["request"]), "{text}");
        }
    }
}

#[test]
fn a_literal_json_path_is_checked_before_the_run_and_a_slot_is_not() {
    let check = |step, path: &str| validate(step, &json!({"args": [path]}));
    assert!(check(Step::JsonNodeExists, "accounts[currency=eur]").is_ok());
    assert!(check(Step::JsonNodeCount, "accounts[abc]").is_err());
    assert!(check(Step::ExtractJson, "a[currency=").is_err());
    assert!(check(Step::JsonNodeExists, "accounts[currency=<<c>>]").is_ok());
    // For an XML or HTML body the argument is a CSS selector or an XPath.
    assert!(check(Step::PrintBodyAs, "//*[contains(@class,'x')]").is_ok());
}

#[test]
fn a_trailing_hash_is_a_count_and_only_count_and_extract_steps_take_it() {
    let check = |step, path: &str| validate(step, &json!({"args": [path]}));
    assert!(check(Step::JsonNodeCount, "accounts.#").is_ok());
    assert!(check(Step::ExtractJson, "accounts[currency=eur].#").is_ok());
    assert!(check(Step::JsonNodeExists, "accounts['#']").is_ok());
    let message = check(Step::JsonNodeExists, "accounts.#").unwrap_err();
    assert!(message.contains("should have N elements"), "{message}");
}

#[test]
fn a_key_that_only_ends_in_a_hash_is_a_key() {
    let check = |step, path: &str| validate(step, &json!({"args": [path]}));
    assert!(check(Step::JsonNodeExists, "skills.c#").is_ok());
    assert!(check(Step::JsonNodeIsNull, "c#").is_ok());
    for count in [
        "#",
        "accounts.#",
        "accounts. # ",
        "root.#",
        "a.#.",
        "a.# .",
        "#.",
    ] {
        assert!(check(Step::JsonNodeExists, count).is_err(), "{count}");
    }
}

#[test]
fn only_the_pair_of_delimiter_breaks_is_taken_off_a_doc_string() {
    assert_eq!(unframe("\none line\n"), "one line");
    assert_eq!(unframe("\n\nx\n\n"), "\nx\n");
    assert_eq!(unframe("\n"), "", "an empty doc string");
    assert_eq!(unframe("x\n"), "x\n", "a macro's YAML block");
    assert_eq!(unframe("\nx"), "\nx");
}
