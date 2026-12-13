//! JSON paths with filters, selections and counts, against the real host and a
//! stub that returns three accounts (two `eur`, one `usd`).

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "`allow-*-in-tests` covers only `#[test]` functions, not the helpers here"
)]

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::routing::get;
use axum::{Json, Router};
use common::{api_project, run};
use serde_json::{Value, json};

fn accounts(order: [&str; 3]) -> Value {
    let accounts: Vec<Value> = order
        .iter()
        .enumerate()
        .map(|(n, currency)| json!({"id": format!("id-{n}"), "currency": currency}))
        .collect();
    json!({"availablePaymentAccounts": accounts})
}

/// `/accounts` and `/shuffled` hold the same accounts in another order;
/// `/growing` has one more `eur` account on every call.
async fn spawn() -> String {
    let calls = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route(
            "/accounts",
            get(|| async { Json(accounts(["eur", "usd", "eur"])) }),
        )
        .route(
            "/shuffled",
            get(|| async { Json(accounts(["usd", "eur", "eur"])) }),
        )
        .route(
            "/growing",
            get(move || {
                let calls = Arc::clone(&calls);
                async move {
                    let n = calls.fetch_add(1, Ordering::SeqCst) + 1;
                    let items: Vec<Value> = (0..n).map(|_| json!({"currency": "eur"})).collect();
                    Json(json!({"items": items}))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve stub");
    });
    format!("http://{address}/")
}

fn run_feature(
    bin: &std::path::Path,
    name: &str,
    base: &str,
    steps: &str,
) -> (i32, String, String) {
    let feature = format!("Feature: json paths\n  Scenario: s\n{steps}");
    let config = api_project(name, base, &feature, "", "");
    run(bin, &config, &[])
}

const PICK: &str = r#"    When I request "/PATH"
    Then the JSON node "availablePaymentAccounts[currency=usd]" should have 1 elements
    And extract "availablePaymentAccounts[currency=usd].id" from JSON as "accountUsd"
    And the JSON node "availablePaymentAccounts[currency=eur]" should have at least 2 elements
    And the JSON node "availablePaymentAccounts[currency=eur]" should have at most 2 elements
    And the JSON node "availablePaymentAccounts[currency=gbp]" should not exist
    And the JSON node "availablePaymentAccounts[currency!=eur]" should exist
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_filter_picks_by_content_in_any_order() {
    let bin = require_bddkit!();
    let base = spawn().await;
    for path in ["accounts", "shuffled"] {
        let (code, stdout, stderr) = run_feature(
            &bin,
            &format!("json-pick-{path}"),
            &base,
            &PICK.replace("PATH", path),
        );
        assert_eq!(code, 0, "{path}\n{stdout}\n{stderr}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_filter_that_matches_two_elements_fails_the_extract_with_the_crates_message() {
    let bin = require_bddkit!();
    let base = spawn().await;
    let (code, stdout, _) = run_feature(
        &bin,
        "json-ambiguous",
        &base,
        r#"    When I request "/accounts"
    Then extract "availablePaymentAccounts[currency=eur].id" from JSON as "id"
"#,
    );
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("2 elements of availablePaymentAccounts match currency=eur")
            && stdout.contains("narrow the filter or use an index"),
        "{stdout}"
    );
    assert!(stdout.contains("(1 assertion)"), "{stdout}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn several_matches_never_pass_a_one_node_step() {
    let bin = require_bddkit!();
    let base = spawn().await;
    for step in [
        r#"the JSON node "availablePaymentAccounts[currency=eur].id" should not be null"#,
        r#"the JSON node "availablePaymentAccounts[currency=eur].id" should be null"#,
        r#"the JSON node "availablePaymentAccounts[currency=eur].id" should not contain "x""#,
    ] {
        let (code, stdout, _) = run_feature(
            &bin,
            "json-several",
            &base,
            &format!("    When I request \"/accounts\"\n    Then {step}\n"),
        );
        assert_eq!(code, 1, "{step}\n{stdout}");
        assert!(
            stdout.contains("2 elements of availablePaymentAccounts"),
            "{stdout}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn should_not_exist_with_a_malformed_path_from_a_variable_is_input_never_a_pass() {
    let bin = require_bddkit!();
    let base = spawn().await;
    let (code, stdout, _) = run_feature(
        &bin,
        "json-malformed-runtime",
        &base,
        r#"    Given set variable "bad" to "availablePaymentAccounts[abc]"
    When I request "/accounts"
    Then the JSON node "<<bad>>" should not exist
"#,
    );
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.contains("(1 input)"), "{stdout}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_literal_path_stops_the_run_before_any_request() {
    let bin = require_bddkit!();
    let base = spawn().await;
    let (code, stdout, stderr) = run_feature(
        &bin,
        "json-malformed-literal",
        &base,
        r#"    When I request "/accounts"
    Then the JSON node "availablePaymentAccounts[abc]" should not exist
"#,
    );
    assert_eq!(code, 2, "{stdout}\n{stderr}");
    assert!(
        format!("{stdout}{stderr}").contains("invalid JSON path"),
        "{stdout}\n{stderr}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_count_step_fails_one_off_its_boundary() {
    let bin = require_bddkit!();
    let base = spawn().await;
    let cases = [
        ("should have 2 elements", 0),
        ("should have 1 elements", 1),
        ("should have 3 elements", 1),
        ("should have at least 2 elements", 0),
        ("should have at least 3 elements", 1),
        ("should have at most 2 elements", 0),
        ("should have at most 1 elements", 1),
    ];
    for (assertion, want) in cases {
        let (code, stdout, _) = run_feature(
            &bin,
            "json-count-boundary",
            &base,
            &format!(
                "    When I request \"/accounts\"\n    Then the JSON node \"availablePaymentAccounts[currency=eur]\" {assertion}\n"
            ),
        );
        assert_eq!(code, want, "{assertion}\n{stdout}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_count_is_polled_until_the_answer_reaches_it() {
    let bin = require_bddkit!();
    let base = spawn().await;
    let (code, stdout, stderr) = run_feature(
        &bin,
        "json-count-eventual",
        &base,
        r#"    When I request "/growing"
    And I expect the next assertion to pass within "2" seconds, checking every "25" milliseconds
    Then the JSON node "items[currency=eur]" should have at least 3 elements
"#,
    );
    assert_eq!(code, 0, "{stdout}\n{stderr}");
}
