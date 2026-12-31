//! The updates of a product's kinds over real HTTP (design.md 4.7; founder, 2026-12-29: "A is correct but must show the rollback tag. every
//! update must be accompanied by tags and reasons"): the administration's rollback declares the earlier version's body as the next version
//! and moves both environment walls to it, and the deploys list, the acts list and a kind's versions show each update with its tag and its
//! reason, a deploy's own or that it stated none. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

mod harness;

use base::id::{self, Uuid};
use base::time::MICROS_PER_SECOND;
use contract::refusal::Refusal;
use contract::wire::Asked;
use engine::command::Command;
use engine::kind_rules::ending::{EndStep, KindEnd};
use harness::{Developer, Product};
use serde_json::{Value, json};
use std::time::Duration;
use support::failure::{Failure, same};

/// The administration's reason for the rollback.
const BROKEN: &str = "version 2 breaks the app";

/// A definitions file of the kinds `names`, each a note that moves by `steps`.
fn file(names: &[&str], steps: &Value) -> String {
    let status = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": ["draft", "published"]}});
    let kinds: Vec<Value> = names
        .iter()
        .map(|name| json!({"name": name, "atom": "entity", "access": "open", "state": "status", "first": "draft", "steps": steps, "facts": [{"name": "status", "sensitive": false, "required": true, "limits": status}]}))
        .collect();
    json!({"kinds": kinds}).to_string()
}

/// The file whose notes only go from draft to published.
fn first(names: &[&str]) -> String {
    file(names, &json!([{"from": "draft", "to": "published"}]))
}

/// The file whose notes go back to draft too.
fn second(names: &[&str]) -> String {
    file(names, &json!([{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}]))
}

/// The list under `name` of `value`.
fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    value.get(name).and_then(Value::as_array).ok_or_else(|| Failure::missing("list", value).within(name))
}

/// Every update of the kind Note that the deploys list of `wall` shows, in its order.
fn updates(product: &Product, developer: &Developer, wall: Uuid) -> Result<Vec<Value>, Failure> {
    let listed = product.reads(developer, wall, "deploys", &Asked::Acts)?;
    let mut shown = Vec::new();
    for row in list(&json!({"deploys": listed.field("deploys")?}), "deploys")? {
        shown.extend(list(row, "updates")?.iter().filter(|update| update.get("kind").and_then(Value::as_str) == Some("Note")).cloned());
    }
    Ok(shown)
}

/// The update `tag` of version `version` of Note for `reason`.
fn updated(tag: &str, version: i64, reason: &str) -> Value {
    json!({"tag": tag, "kind": "Note", "version": version, "reason": reason})
}

/// `shown` is the rollback to version `version`, restoring version 1, its reason naming why the administration ordered it.
fn rolled(shown: &Value, version: i64) -> Result<(), Failure> {
    let said = (shown.get("tag"), shown.get("version"), shown.get("restores"));
    same("the rollback shown", &said, &(Some(&json!("rollback")), Some(&json!(version)), Some(&json!(1_i64))))?;
    if shown.get("reason").and_then(Value::as_str).is_some_and(|reason| reason.contains(BROKEN)) { Ok(()) } else { Err(Failure::missing("the administration's reason", shown)) }
}

#[test]
fn audited_a_rollback_restores_the_earlier_body_as_the_next_version_on_both_walls_and_every_read_shows_its_tag_and_reason() -> Result<(), Failure> {
    let product = Product::made()?;
    for developer in [&product.sandbox, &product.production] {
        product.deploys(developer, &first(&["Note"]), Some("the first release"))?;
        product.deploys(developer, &second(&["Note"]), Some("a note goes back to draft"))?;
    }
    // The version is declared first, and no wall moves until the sealer signed it: the same order again finishes.
    product.rolls_back(BROKEN)?.refused(404, Refusal::HeadUnknown.code(), "the order before the sealer signed the version")?;
    same("the sandbox before the order finished", &updates(&product, &product.sandbox, product.sandbox.environment())?.len(), &2)?;
    product.seal()?;
    same("the walls the order moved", product.rolls_back(BROKEN)?.field("moved")?, &json!(2_i64))?;
    for (developer, wall, tag) in [(&product.sandbox, product.project, "declared"), (&product.sandbox, product.sandbox.environment(), "moved"), (&product.production, product.production.environment(), "moved")] {
        match updates(&product, developer, wall)?.as_slice() {
            [one, two, three] => {
                same("the updates before the rollback", &[one, two], &[&updated(tag, 1, "the first release"), &updated(tag, 2, "a note goes back to draft")])?;
                rolled(three, 3)?;
            }
            other => return Err(Failure::unequal("the updates of the wall", "two and the rollback", other).within(&wall)),
        }
    }
    // The acts list and the kind's versions show the same update, and no version left the record.
    let (developer, wall) = (&product.sandbox, product.sandbox.environment());
    let acts = product.reads(developer, wall, "acts", &Asked::Acts)?;
    let newest = acts.field("acts")?.get(0).ok_or_else(|| Failure::missing("newest act", &acts))?;
    match list(newest, "updates")?.as_slice() {
        [only] => rolled(only, 3)?,
        other => return Err(Failure::unequal("the updates of the newest act", "the rollback", other)),
    }
    let versions = product.reads(developer, wall, "kinds/Note/versions", &Asked::KindVersions)?;
    let held = list(&versions.body, "versions")?;
    same("the versions the wall holds", &held.len(), &3)?;
    rolled(held.first().and_then(|latest| latest.get("update")).ok_or_else(|| Failure::missing("update of the latest version", &versions))?, 3)?;
    // The order again moves nothing further back, and a deploy goes on from the version in force.
    same("the walls the same order again moved", product.rolls_back(BROKEN)?.field("moved")?, &json!(0_i64))?;
    product.deploys(developer, &second(&["Note"]), Some("the note's step is repaired"))?;
    same("the update after the rollback", &updates(&product, developer, wall)?.last(), &Some(&updated("moved", 4, "the note's step is repaired")))
}

#[test]
fn compatible_a_deploy_that_states_no_reason_is_served_and_shown_as_stating_none_and_a_blank_one_is_refused() -> Result<(), Failure> {
    let product = Product::made()?;
    let developer = &product.sandbox;
    product.deploys(developer, &first(&["Note"]), None)?;
    let unstated = json!({"tag": "moved", "kind": "Note", "version": 1_i64, "reason": null});
    same("the update of a deploy that stated no reason", &updates(&product, developer, developer.environment())?, &vec![unstated])?;
    product.calls(developer, &second(&["Note"]), Some("  "), &[])?.refused(400, transaction::refusal::Refusal::ReasonBlank.code(), "a deploy with a blank reason")
}

#[test]
fn audited_each_step_of_a_kinds_end_is_listed_and_a_retired_kind_shows_the_reason_of_the_step_that_ended_it() -> Result<(), Failure> {
    let product = Product::made()?;
    let developer = &product.sandbox;
    let wall = developer.environment();
    product.deploys(developer, &first(&["Memo", "Note"]), Some("the first release"))?;
    product.deploys(developer, &first(&["Memo"]), Some("nobody writes notes"))?;
    let deprecated = json!({"tag": "deprecated", "kind": "Note", "reason": "nobody writes notes"});
    same("the last update of the kind left out", &updates(&product, developer, wall)?.last(), &Some(&deprecated))?;
    let ends = id::micros(id::issue())?.checked_add(MICROS_PER_SECOND).ok_or_else(|| Failure::overflow("a second from now"))?;
    let mut early = Command::new(developer.signer(wall)?, String::from("the notes go today"), Vec::new())?;
    for fact in KindEnd::of("Note", EndStep::EndsAt(ends)).facts()? {
        early = early.action_stating(fact);
    }
    let sent = product.calls(developer, &first(&["Memo"]), Some("the notes go today"), &[(wall, early)])?;
    same("the acts applied", &list(&sent.body, "applied")?.len(), &1)?;
    let moved = json!({"tag": "end_moved", "kind": "Note", "ends": ends, "reason": "the notes go today"});
    same("the last update of the kind", &updates(&product, developer, wall)?.last(), &Some(&moved))?;
    // The kind retires when its end comes, by no act.
    let retired = loop {
        let listed = product.reads(developer, wall, "deploys", &Asked::Acts)?;
        let retired = listed.field("retired")?.clone();
        if retired != json!([]) || id::micros(id::issue())? > ends.checked_add(MICROS_PER_SECOND).ok_or_else(|| Failure::overflow("a second after the end"))? {
            break retired;
        }
        // A sandbox key is served 25 requests a second.
        support::project::run(async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            Ok(())
        })?;
    };
    let update = retired.get(0).and_then(|only| only.get("update"));
    same("the retired kind", &update, &Some(&json!({"tag": "retired", "kind": "Note", "ends": ends, "reason": "the notes go today"})))
}
