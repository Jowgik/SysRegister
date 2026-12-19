//! A refusal that wraps a cause shows it (the founder, 2026-11-27, on POST /v1/platform/products answering 500 with only JG661): the body
//! keeps its `code` and adds a typed `cause`, over real HTTP, for a founding the engine does not apply.

use crate::harness::{Server, Wall};
use contract::wire::Environment;
use serde_json::Value;

/// A founding whose key is not the one that signed it is refused JG661 and the body names why: the founding was unproven, by the trigger
/// unit's own code.
#[test]
fn correct_a_founding_the_engine_does_not_apply_shows_its_cause() -> Result<(), String> {
    let server = Server::start()?;
    let reply = Wall::found_unproven(&server, Environment::Sandbox)?;
    let code = reply.body.get("code").and_then(Value::as_str);
    let cause = reply.body.get("cause");
    let kind = cause.and_then(|cause| cause.get("kind")).and_then(Value::as_str);
    let inner = cause.and_then(|cause| cause.get("code")).and_then(Value::as_str);
    if code == Some("JG661") && kind == Some("unproven") && inner == Some("JG411") {
        Ok(())
    } else {
        Err(format!("want JG661 with the cause unproven JG411, got {reply:?}"))
    }
}

/// A refusal that wraps no cause keeps its body as it was: its code and nothing more.
#[test]
fn compatible_a_refusal_with_no_cause_shows_none() -> Result<(), String> {
    let server = Server::start()?;
    let reply = server.send("GET", "/v1/nowhere", None, None)?;
    if reply.body.get("code").and_then(Value::as_str) == Some("JG1504") && reply.body.get("cause").is_none() {
        Ok(())
    } else {
        Err(format!("want JG1504 and no cause, got {reply:?}"))
    }
}
