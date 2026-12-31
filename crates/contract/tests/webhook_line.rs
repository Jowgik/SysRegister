//! The webhook store's line (ADR 0014; `contract::webhook`): an endpoint and a delivery written to their JSON line and read back to the
//! same value, the file's place under a product's folder, and a line that holds another id, another outcome or another key refused at
//! read. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id;
use contract::webhook::{self, Delivered, WebhookLine};
use std::path::Path;
use support::failure::Failure;

fn written(line: &WebhookLine) -> Result<String, serde_json::Error> {
    serde_json::to_string(line)
}

fn read(text: &str) -> Result<WebhookLine, serde_json::Error> {
    serde_json::from_str(text)
}

#[track_caller]
fn refused(text: &str) -> Result<(), Failure> {
    match serde_json::from_str::<WebhookLine>(text) {
        Ok(line) => Err(Failure::unequal("what the line was read as", "a refusal", &line).within(text)),
        Err(_refused) => Ok(()),
    }
}

#[test]
fn an_endpoint_line_reads_back_as_written() -> Result<(), Failure> {
    let line = WebhookLine::Endpoint { wall: id::issue(), id: id::issue(), url: webhook::Address::parse("https://hooks.example/jowgik").map_err(contract::refusal::Refusal::from)?, signing_key_id: id::issue() };
    let text = written(&line)?;
    let back = read(&text)?;
    if back != line {
        return Err(Failure::unequal("the line read back", &line, &back).within(&text));
    }
    if !text.starts_with("{\"kind\":\"endpoint\"") {
        return Err(Failure::missing("endpoint tag first", &text));
    }
    Ok(())
}

#[test]
fn a_delivery_line_reads_back_as_written() -> Result<(), Failure> {
    for (outcome, word) in [(Delivered::Delivered, "delivered"), (Delivered::Failed, "failed")] {
        let line = WebhookLine::Delivery { wall: id::issue(), endpoint: id::issue(), at: 1_797_338_096_000_000, outcome: outcome.clone(), http_status: Some(502), attempts: 18 };
        let text = written(&line)?;
        let back = read(&text)?;
        if back != line {
            return Err(Failure::unequal("the line read back", &line, &back).within(&text));
        }
        if !text.contains(&format!("\"outcome\":\"{word}\"")) || outcome.word() != word {
            return Err(Failure::unequal("the word of the outcome", word, &(outcome.word(), &text)).within(&outcome));
        }
    }
    Ok(())
}

#[test]
fn the_store_is_webhooks_jsonl_in_the_service_folder() -> Result<(), Failure> {
    let at = webhook::file(Path::new("/products/p1"));
    if at != Path::new("/products/p1/service/webhooks.jsonl") {
        return Err(Failure::unequal("the webhook store's path", Path::new("/products/p1/service/webhooks.jsonl"), &at));
    }
    Ok(())
}

#[test]
fn a_line_with_an_id_that_is_not_version_7_is_refused() -> Result<(), Failure> {
    let wall = id::issue();
    let key = id::issue();
    // A version-4 id where the endpoint's id stands.
    refused(&format!("{{\"kind\":\"endpoint\",\"wall\":\"{wall}\",\"id\":\"9b2e4c0a-1f3d-4e5a-8b6c-7d8e9f0a1b2c\",\"url\":\"https://hooks.example\",\"signing_key_id\":\"{key}\"}}"))?;
    refused(&format!("{{\"kind\":\"endpoint\",\"wall\":\"{wall}\",\"id\":\"no id\",\"url\":\"https://hooks.example\",\"signing_key_id\":\"{key}\"}}"))
}

#[test]
fn a_delivery_with_another_outcome_or_a_negative_count_is_refused() -> Result<(), Failure> {
    let wall = id::issue();
    let endpoint = id::issue();
    refused(&format!("{{\"kind\":\"delivery\",\"wall\":\"{wall}\",\"endpoint\":\"{endpoint}\",\"at\":1,\"outcome\":\"sent\",\"http_status\":200,\"attempts\":1}}"))?;
    refused(&format!("{{\"kind\":\"delivery\",\"wall\":\"{wall}\",\"endpoint\":\"{endpoint}\",\"at\":1,\"outcome\":\"failed\",\"http_status\":null,\"attempts\":-1}}"))?;
    refused(&format!("{{\"kind\":\"delivery\",\"wall\":\"{wall}\",\"endpoint\":\"{endpoint}\",\"at\":1,\"outcome\":\"failed\",\"http_status\":70000,\"attempts\":1}}"))
}

#[test]
fn a_line_with_a_key_it_does_not_name_or_another_kind_is_refused() -> Result<(), Failure> {
    let wall = id::issue();
    let endpoint = id::issue();
    refused(&format!("{{\"kind\":\"delivery\",\"wall\":\"{wall}\",\"endpoint\":\"{endpoint}\",\"at\":1,\"outcome\":\"failed\",\"http_status\":null,\"attempts\":1,\"body\":\"x\"}}"))?;
    refused(&format!("{{\"kind\":\"retry\",\"wall\":\"{wall}\",\"endpoint\":\"{endpoint}\"}}"))
}
