//! The per-key request limit is counted once per request, at the one place every signed request enters the front (ADR 0005 section 6;
//! founder, 2026-12-01: "FIX ROOT NOW"): a deploy that carries more acts than a key may make requests in a second is applied, because
//! it is one request, and separate act and read requests over the limit in one second from one key are still refused JG1508 (429). The
//! harness is the def_transaction tests' own file, included once and not copied. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`.

#[path = "../def_transaction/harness.rs"]
mod harness;

use crate::harness::{Deployer, Reply, Server, Wall, shown};
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::command::Command;
use serve::deploy::Target;
use contract::wire::{Asked, Environment};
use record::path::Move;
use serde_json::{Value, json};
use std::sync::Barrier;

/// The code of a key past its requests in a second.
const OVER_THE_LIMIT: &str = "JG1508";

/// How many kinds the deploy declares: each is one act on the project and one on the wall, so a call carries more acts than the
/// sandbox limit.
const KINDS: usize = 30;

/// A kind as the definitions file writes it: a state of two values and one required fact.
fn kind(name: &str) -> Value {
    json!({
        "name": name,
        "atom": "entity",
        "access": "open",
        "state": "status",
        "first": "open",
        "steps": [{"from": "open", "to": "frozen"}, {"from": "frozen", "to": "open"}],
        "facts": [{
            "name": "status",
            "sensitive": false,
            "required": true,
            "limits": {"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": {"only": ["open", "frozen"]}}
        }]
    })
}

/// The name of the first kind of the file.
const FIRST: &str = "Kindaa";

/// The file of `KINDS` kinds, each named by two letters.
fn file() -> String {
    let kinds: Vec<Value> = ('a'..='o').flat_map(|first| ('a'..='b').map(move |second| format!("Kind{first}{second}"))).take(KINDS).map(|name| kind(&name)).collect();
    json!({"kinds": kinds}).to_string()
}

/// A project wall (live) and a developer's sandbox wall under it, with the server both live on.
fn walls() -> Result<(Server, Wall, Wall), String> {
    let server = Server::start()?;
    let project = Wall::found(&server, Environment::Live)?;
    let sandbox = Wall::found_under(&server, Environment::Sandbox, &project)?;
    Ok((server, project, sandbox))
}

/// The sandbox key's limit of requests a second.
fn limit() -> Result<usize, String> {
    usize::try_from(Environment::Sandbox.requests_a_second()).map_err(shown)
}

/// The deploy of the file of thirty kinds, run to its end: every call's answer.
fn deployed(server: &Server, project: &Wall, sandbox: &Wall) -> Result<Vec<serve::deploy::DeployAnswer>, String> {
    Deployer { server, project, wall: sandbox, target: Target::Sandbox }.run(&file())
}

/// The replies of `sent` requests made at once, the thread of number `n` calling `send(n)`.
fn burst(sent: usize, send: impl Fn(usize) -> Result<Reply, String> + Sync) -> Result<Vec<Reply>, String> {
    let barrier = Barrier::new(sent);
    std::thread::scope(|scope| {
        let senders: Vec<_> = (0..sent)
            .map(|number| {
                let (barrier, send) = (&barrier, &send);
                scope.spawn(move || {
                    let _released = barrier.wait();
                    send(number)
                })
            })
            .collect();
        senders.into_iter().map(|sender| sender.join().map_err(|_lost| String::from("a sender of the burst was lost")).and_then(|reply| reply)).collect()
    })
}

/// Three times the limit of requests made at once by one key in one second: at most two seconds' limit are answered, every other reply is
/// the refusal JG1508 with 429, and at least the limit are refused.
fn held_to_the_limit(replies: &[Reply], limit: usize) -> Result<(), String> {
    let over: Vec<&Reply> = replies.iter().filter(|reply| reply.status == 429).collect();
    for reply in &over {
        reply.refused(429, OVER_THE_LIMIT, "a request over the limit")?;
    }
    let answered = replies.len().saturating_sub(over.len());
    let two_seconds = limit.saturating_mul(2);
    if over.len() >= limit && answered <= two_seconds {
        Ok(())
    } else {
        Err(format!("want at least {limit} refused {OVER_THE_LIMIT} and at most {two_seconds} answered, got {} refused and {answered} answered", over.len()))
    }
}

/// A deploy is one request: the calls of a deploy of thirty kinds carry more acts than a sandbox key may make requests in a second, and
/// each is applied, the deploy finishing, with no JG1508.
#[test]
fn correct_a_deploy_carrying_more_acts_than_the_limit_is_applied_as_one_request() -> Result<(), String> {
    let (server, project, sandbox) = walls()?;
    let limit = limit()?;
    let answers = deployed(&server, &project, &sandbox)?;
    let most = answers.iter().map(|answer| answer.applied().len()).fold(0, usize::max);
    if most <= limit {
        return Err(format!("the largest call carried {most} acts, no more than the limit {limit}: the deploy does not test the count"));
    }
    if answers.last().is_some_and(|last| last.done() && last.refused().is_none()) { Ok(()) } else { Err(format!("the deploy did not finish: {answers:?}")) }
}

/// The body of a start of one unit of `kind`, written with names.
fn start_body(kind: &str) -> Value {
    let fact = json!({"name": "status", "value": {"type": "text", "value": "open"}, "stance": "assert"});
    let mut body = json!({
        "reason": "starts a unit",
        "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [], "changes": [], "reads": [], "joins": [], "leaves": [],
        "keys_begun": [], "keys_ended": [], "trigger_facts": [], "trigger_under": "generic", "action_facts": [], "transaction_facts": [],
        "transaction_under": "generic", "call": "nothing",
    });
    if let Value::Object(parts) = &mut body {
        let _earlier = parts.insert(String::from("starts"), json!([{"kind": kind, "facts": [fact]}]));
    }
    body
}

/// After the deploy, the same key starts a unit of the first kind through the named route and the act route: two more requests, both
/// answered, the act applied.
#[test]
fn correct_a_key_acts_after_its_deploy_as_before() -> Result<(), String> {
    let (server, project, sandbox) = walls()?;
    let answers = deployed(&server, &project, &sandbox)?;
    if !answers.last().is_some_and(serve::deploy::DeployAnswer::done) {
        return Err(format!("the deploy did not finish: {answers:?}"));
    }
    let text = start_body(FIRST).to_string();
    let proof = sandbox.proof_json(Asked::Written.named(sandbox.wall, &text).map_err(shown)?)?;
    let asked = json!({"project": project.wall.to_string(), "body": text, "proof": proof});
    let turned = server.send("POST", &format!("/v1/walls/{}/acts/named", sandbox.wall), None, Some(&asked))?;
    let started = sandbox.act_text(&server, &turned.text("body", "the translation")?, Operation::Start)?;
    let _transaction = started.applied("a unit started")?;
    let units: Vec<Uuid> = started.units()?;
    if units.len() == 1 { Ok(()) } else { Err(format!("want one unit, got {started:?}")) }
}

/// Separate act requests are each one request: three times the limit sent at once by one key are held to the limit.
#[test]
fn correct_separate_act_requests_over_the_limit_in_one_second_are_refused_jg1508() -> Result<(), String> {
    let (server, _project, sandbox) = walls()?;
    let limit = limit()?;
    let sent = limit.checked_mul(3).ok_or_else(|| String::from("a burst beyond range"))?;
    let commands: Vec<Command> = (0..sent)
        .map(|_each| {
            let moved = Move::declared(id::issue(), 1, id::issue(), id::issue()).map_err(shown)?;
            Command::new(sandbox.signer()?, String::from("moves value"), vec![moved]).map_err(shown)
        })
        .collect::<Result<_, String>>()?;
    let replies = burst(sent, |number| commands.get(number).ok_or_else(|| String::from("no command for a sender")).and_then(|command| sandbox.act_command(&server, command)))?;
    held_to_the_limit(&replies, limit)
}

/// Separate read requests are each one request: three times the limit sent at once by one key are held to the limit.
#[test]
fn correct_separate_read_requests_over_the_limit_in_one_second_are_refused_jg1508() -> Result<(), String> {
    let (server, _project, sandbox) = walls()?;
    let limit = limit()?;
    let sent = limit.checked_mul(3).ok_or_else(|| String::from("a burst beyond range"))?;
    let path = format!("/v1/walls/{}/kinds", sandbox.wall);
    let proof = sandbox.proof_json(Asked::Kinds.hash(sandbox.wall).map_err(shown)?)?;
    let replies = burst(sent, |_number| server.send("GET", &path, Some(&proof), None))?;
    held_to_the_limit(&replies, limit)
}
