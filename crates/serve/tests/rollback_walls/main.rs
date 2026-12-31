//! The administration's rollback of two walls that hold the same two versions, over real HTTP (design.md 4.7: "a rollback declares the earlier
//! version's body as the next version and moves the walls to it, so every version stays in the record"): one version is declared for both
//! walls, the project, the sandbox and the live wall each show it with its tag and its reason, the same order again moves nothing, and a
//! deploy goes on from it. The harness is the one of `tests/rollback`, read through `#[path]` so there is one copy of it. No assert macro
//! (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../rollback/harness.rs"]
mod harness;

use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Asked;
use harness::{Developer, Product};
use serde_json::{Value, json};
use support::failure::{Failure, same};

/// The administration's reason for the rollback.
const BROKEN: &str = "version 2 breaks the app";

/// A definitions file of the kind Note, which moves by `steps`.
fn file(steps: &Value) -> String {
    let status = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": ["draft", "published"]}});
    json!({"kinds": [{"name": "Note", "atom": "entity", "access": "open", "state": "status", "first": "draft", "steps": steps, "facts": [{"name": "status", "sensitive": false, "required": true, "limits": status}]}]}).to_string()
}

/// The list under `name` of `value`.
fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    value.get(name).and_then(Value::as_array).ok_or_else(|| Failure::missing("list", value).within(name))
}

/// Every update of the kind Note that the deploys list of `wall` shows, in its order.
fn updates(product: &Product, developer: &Developer, wall: Uuid) -> Result<Vec<Value>, Failure> {
    let listed = product.reads(developer, wall, "deploys", &Asked::Acts)?;
    let _answered = listed.field("deploys")?;
    let mut shown = Vec::new();
    for row in list(&listed.body, "deploys")? {
        shown.extend(list(row, "updates")?.iter().filter(|update| update.get("kind").and_then(Value::as_str) == Some("Note")).cloned());
    }
    Ok(shown)
}

/// The update `tag` of version `version` of Note for `reason`.
fn updated(tag: &str, version: i64, reason: &str) -> Value {
    json!({"tag": tag, "kind": "Note", "version": version, "reason": reason})
}

/// `shown` is the rollback to version 3, restoring version 1, its reason naming why the administration ordered it.
fn rolled(shown: &Value) -> Result<(), Failure> {
    let said = (shown.get("tag"), shown.get("version"), shown.get("restores"));
    same("the rollback shown", &said, &(Some(&json!("rollback")), Some(&json!(3_i64)), Some(&json!(1_i64))))?;
    if shown.get("reason").and_then(Value::as_str).is_some_and(|reason| reason.contains(BROKEN)) { Ok(()) } else { Err(Failure::missing("the administration's reason", shown)) }
}

#[test]
fn audited_one_version_restores_the_earlier_body_on_both_walls_and_every_read_shows_its_tag_and_reason() -> Result<(), Failure> {
    let product = Product::made()?;
    let second = file(&json!([{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}]));
    for (definitions, why) in [(file(&json!([{"from": "draft", "to": "published"}])), "the first release"), (second.clone(), "a note goes back to draft")] {
        for developer in [&product.sandbox, &product.production] {
            product.deploys(developer, &definitions, Some(why))?;
        }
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
                rolled(three)?;
            }
            other => return Err(Failure::unequal("the updates of the wall", "two and the rollback", other).within(&wall)),
        }
    }
    // The acts list and the kind's versions show the same update, and no version left the record.
    let (developer, wall) = (&product.sandbox, product.sandbox.environment());
    let acts = product.reads(developer, wall, "acts", &Asked::Acts)?;
    let newest = acts.field("acts")?.get(0).ok_or_else(|| Failure::missing("newest act", &acts))?;
    match list(newest, "updates")?.as_slice() {
        [only] => rolled(only)?,
        other => return Err(Failure::unequal("the updates of the newest act", "the rollback", other)),
    }
    let versions = product.reads(developer, wall, "kinds/Note/versions", &Asked::KindVersions)?;
    let held = list(&versions.body, "versions")?;
    same("the versions the wall holds", &held.len(), &3)?;
    rolled(held.first().and_then(|latest| latest.get("update")).ok_or_else(|| Failure::missing("update of the latest version", &versions))?)?;
    // The order again moves nothing further back, and a deploy goes on from the version in force.
    same("the walls the same order again moved", product.rolls_back(BROKEN)?.field("moved")?, &json!(0_i64))?;
    product.deploys(developer, &second, Some("the note's step is repaired"))?;
    same("the update after the rollback", &updates(&product, developer, wall)?.last(), &Some(&updated("moved", 4, "the note's step is repaired")))
}
