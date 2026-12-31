//! The speed bar (ADR 0005 section 5, bar 14): what the lookup of names costs a write. A write by ids is signed and posted to the acts route;
//! a write by names asks `POST /v1/walls/{wall}/acts/named` for the body first, then signs and posts it the same way. The test starts the
//! same note `WRITES` times each way and prints the median and the mean of each, in microseconds, with the lookup's share (run with
//! `--nocapture`). It fails only when a write does not apply. The numbers are of the machine they ran on, not a limit.

use crate::harness::{Deployer, Server, KeyedWall};
use support::failure::Failure;
use crate::product::{Made, notes};
use action::operation::Operation;
use serve::deploy::Target;
use contract::names::Names;
use contract::wire::Asked;
use serde_json::{Value, json};
use std::io::Write as _;
use std::time::{Duration, Instant};

/// How many writes each way is timed over.
const WRITES: usize = 25;

/// The body of a start of one note, its two facts as given.
fn start(status: &Value, title: &Value) -> String {
    let mut body = json!({
        "reason": "starts a note", "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [], "starts": [], "changes": [], "reads": [],
        "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [], "trigger_facts": [], "trigger_under": "generic", "action_facts": [],
        "transaction_facts": [], "transaction_under": "generic", "call": "nothing",
    });
    if let Value::Object(parts) = &mut body {
        let _earlier = parts.insert(String::from("starts"), json!([{"kind": "Note", "version": 1_i64, "facts": [status, title]}]));
    }
    body.to_string()
}

/// A text fact, by `key` (`attribute` or `name`) and its `value`.
fn fact(key: &str, value: &str, words: &str) -> Value {
    json!({key: value, "value": {"type": "text", "value": words}, "stance": "assert"})
}

/// The median and the mean of `times`, in microseconds.
fn summary(times: &mut [Duration]) -> Result<(u128, u128), Failure> {
    times.sort_unstable();
    let median = times.get(times.len() / 2).ok_or_else(|| Failure::missing("time taken", times))?.as_micros();
    let total: u128 = times.iter().map(Duration::as_micros).sum();
    let count = u128::try_from(times.len())?;
    Ok((median, total.checked_div(count).ok_or_else(|| Failure::missing("time taken", times))?))
}

/// Writes by ids and by names are timed and printed; each applies.
#[test]
fn speed_a_write_by_names_against_a_write_by_ids() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Made::started(&server)?;
    // The live wall: a live key may make 100 requests a second against a sandbox key's 25 (ADR 0005 section 6), and a write by names is two.
    let sandbox: KeyedWall = made.live(&server)?;
    let finished = Deployer { server: &server, project: &made.project, wall: &sandbox, target: Target::Production }.run(&notes())?;
    if !finished.last().is_some_and(serve::deploy::DeployAnswer::done) {
        return Err(Failure::missing("end of the deploy", &finished));
    }
    let names = Names::of(made.project.wall);
    let (status, title) = (names.attribute("status")?.to_string(), names.attribute("title")?.to_string());
    let by_id = start(&fact("attribute", &status, "draft"), &fact("attribute", &title, "a note"));
    let by_name = start(&fact("name", "status", "draft"), &fact("name", "title", "a note"));
    let (mut plain, mut translated, mut lookup) = (Vec::with_capacity(WRITES), Vec::with_capacity(WRITES), Vec::with_capacity(WRITES));
    for _write in 0..WRITES {
        let began = Instant::now();
        let _by_ids = sandbox.act_text(&server, &by_id, &Operation::Start)?.applied("a write by ids")?;
        plain.push(began.elapsed());
        let began = Instant::now();
        let proof = sandbox.proof_json(Asked::Written.named(sandbox.wall, &by_name)?)?;
        let asked = json!({"project": made.project.wall.to_string(), "body": by_name, "proof": proof});
        let turned = server.send("POST", &format!("/v1/walls/{}/acts/named", sandbox.wall), None, Some(&asked))?;
        lookup.push(began.elapsed());
        let exact = turned.text("body", "the translation")?;
        let _by_names = sandbox.act_text(&server, &exact, &Operation::Start)?.applied("a write by names")?;
        translated.push(began.elapsed());
    }
    let ((plain_median, plain_mean), (named_median, named_mean), (lookup_median, lookup_mean)) = (summary(&mut plain)?, summary(&mut translated)?, summary(&mut lookup)?);
    writeln!(std::io::stdout(), "name lookup, {WRITES} writes each: by ids median {plain_median} us mean {plain_mean} us; by names median {named_median} us mean {named_mean} us; the lookup alone median {lookup_median} us mean {lookup_mean} us")?;
    Ok(())
}
