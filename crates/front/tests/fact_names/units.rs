//! A unit reads as on the version its wall holds (founder, 2026-11-27: "do you show old versions of python to new python users?"; design.md
//! 4.7: "Every unit is on the version its wall holds, and old entries keep the version they were made under"), over real HTTP: a note
//! started under version 1 of its kind, the wall moved to version 2 by a second deploy, then the units list and the by-name read show the
//! unit on version 2 while the versions read keeps the unit's start under version 1.

use crate::harness::{Deployer, Server, KeyedWall};
use action::operation::Operation;
use base::id::Uuid;
use contract::names::Names;
use contract::wire::Environment;
use serde_json::{Value, json};
use support::failure::Failure;

/// The definitions file of the note kind: a status and a title, and from version 2 an optional pin.
fn notes(pinned: bool) -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
    let mut facts = vec![
        json!({"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published"]}))}),
        json!({"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))}),
    ];
    if pinned {
        facts.push(json!({"name": "pin", "sensitive": false, "required": false, "limits": text(&json!("any"))}));
    }
    json!({"kinds": [{"name": "Note", "atom": "entity", "access": "open", "state": "status", "first": "draft", "steps": [{"from": "draft", "to": "published"}], "facts": facts}]}).to_string()
}

/// A body that starts one note of version 1, stating its status and title by attribute.
fn start(project: Uuid) -> Result<Value, Failure> {
    let names = Names::of(project);
    let text = |name: &str, words: &str| -> Result<Value, Failure> {
        let attribute = names.attribute(name)?;
        Ok(json!({"attribute": attribute.to_string(), "value": {"type": "text", "value": words}, "stance": "assert"}))
    };
    Ok(json!({
        "reason": "starts a note",
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [{"kind": "Note", "version": 1, "facts": [text("status", "draft")?, text("title", "first note")?]}],
        "changes": [],
        "reads": [],
        "joins": [],
        "leaves": [],
        "keys_begun": [],
        "keys_ended": [],
        "trigger_facts": [],
        "trigger_under": "generic",
        "action_facts": [],
        "transaction_facts": [],
        "transaction_under": "generic",
        "call": "nothing",
    }))
}

/// The version a read answers for the unit `unit` in the list of the kind Note.
fn listed_version(list: &Value, unit: Uuid) -> Option<i64> {
    list.get("units")?.as_array()?.iter().find(|each| each.get("unit").and_then(Value::as_str) == Some(unit.to_string().as_str()))?.get("version")?.as_i64()
}

/// A note started under version 1 and a wall moved to version 2: the list and the by-name read answer version 2, and the versions read
/// keeps the unit's start under version 1.
#[test]
fn correct_a_unit_reads_on_the_version_its_wall_holds_and_its_start_keeps_its_own() -> Result<(), Failure> {
    let server = Server::start()?;
    let project = KeyedWall::found(&server, &Environment::Live)?;
    let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
    let deployer = Deployer { server: &server, project: &project, wall: &sandbox };
    let first = deployer.run(&notes(false))?;
    if !first.last().is_some_and(serve::deploy::DeployAnswer::done) {
        return Err(Failure::missing("end of the first deploy", &first));
    }
    let made = sandbox.act_body(&server, &start(project.wall)?, &Operation::Start)?;
    let _applied = made.applied("the note started under version 1")?;
    let unit = *made.units()?.first().ok_or_else(|| Failure::missing("one unit", &made))?;
    let before = sandbox.listed(&server, "Note")?;
    if listed_version(&before.body, unit) != Some(1) {
        return Err(Failure::unequal("the listed version before the move", &1, &before));
    }
    let second = deployer.run(&notes(true))?;
    if !second.last().is_some_and(serve::deploy::DeployAnswer::done) {
        return Err(Failure::missing("end of the second deploy", &second));
    }
    let after = sandbox.listed(&server, "Note")?;
    if listed_version(&after.body, unit) != Some(2) {
        return Err(Failure::unequal("the listed version after the move", &2, &after));
    }
    let read = sandbox.named(&server, project.wall, unit, &["status"])?;
    if read.body.get("kind_version").and_then(Value::as_i64) != Some(2) {
        return Err(Failure::unequal("the version of the by-name read after the move", &2, &read));
    }
    let versions = sandbox.versions(&server, unit)?;
    if versions.body.get("kind_version").and_then(Value::as_i64) != Some(1) {
        return Err(Failure::unequal("the version the versions read keeps for the start", &1, &versions));
    }
    Ok(())
}
