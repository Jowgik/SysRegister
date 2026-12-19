//! `GET /v1/walls/{wall}/grants`: a wall's grants with their scopes as words (defects.md row 139).

use crate::asked::{field, list, request, text, texts};
use crate::setup::{Ask, Narrow, Scene, body, with};
use action::operation::Operation;
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The read of the grants of `wall`, with the query `query`.
fn grants_of(wall: Uuid, query: &str) -> Result<Ask, String> {
    request(wall, &format!("grants{query}"), Asked::Grants)
}

/// The founding's grants are each listed once, open, the start grant among them, and read two at a time they are the same grants.
#[test]
fn correct_a_walls_grants_are_listed_with_their_operation_and_scope_a_page_at_a_time() -> Result<(), String> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let whole = scene.client.get(&scene.server, &grants_of(wall, "")?)?;
    let grants = list(whole.answered("the grants")?, "grants")?;
    let want = texts(grants, "grant")?;
    let operations: BTreeSet<String> = texts(grants, "operation")?.into_iter().collect();
    for operation in ["start", "state", "join", "leave", "move", "read", "grant"] {
        if !operations.contains(operation) {
            return Err(format!("the founding's grants: want one of {operation}, got {operations:?}"));
        }
    }
    if grants.iter().any(|grant| grant.get("open").and_then(Value::as_bool) != Some(true) || grant.get("scope") != Some(&json!([]))) {
        return Err(format!("the founding's grants: want each open with no clause, got {grants:?}"));
    }
    let mut paged: Vec<String> = Vec::new();
    let mut query = String::from("?limit=2");
    for _page in 0..=want.len() {
        let read = scene.client.get(&scene.server, &grants_of(wall, &query)?)?;
        let answer = read.answered("a page of the grants")?;
        paged.extend(texts(list(answer, "grants")?, "grant")?);
        let next = text(answer, "next")?;
        if next.is_empty() {
            break;
        }
        query = format!("?limit=2&after={next}");
    }
    if want.is_sorted() && paged == want { Ok(()) } else { Err(format!("want the grants {want:?} in the order of their ids, two a page, got {paged:?}")) }
}

/// A grant is of the wall's agents: a reader whose grant reaches only its own units, and an agent that holds no read grant, are refused
/// JG1032; a bad signature JG411.
#[test]
fn enforced_a_walls_grants_are_read_only_under_a_grant_that_reaches_the_wall() -> Result<(), String> {
    let scene = Narrow::built()?;
    let ask = grants_of(scene.client.wall, "")?;
    scene.client.get(&scene.server, &ask)?.refused(403, "JG1032", "the grants read under a narrow grant")?;
    scene.other.get(&scene.server, &ask)?.refused(403, "JG1032", "the grants read with no read grant")?;
    scene.client.forged(&scene.server, &ask)?.refused(403, "JG411", "the grants read with another secret")
}

/// Each clause of a scope is shown under its own word with what it limits and nothing of another clause.
#[test]
fn correct_each_clause_of_a_scope_is_shown_as_words() -> Result<(), String> {
    use base::mark::Read;
    use engine::grant::{Clause, Clauses, Row};
    let (wall, node, attribute, measure) = (base::id::issue(), base::id::issue(), base::id::issue(), base::id::issue());
    let scope = Clauses::open().within(Clause::Kind(String::from("Note"))).within(Clause::Fields([attribute].into())).within(Clause::Moves { measure, at_most: 500 });
    let shown = serde_json::to_value(serve::grants::GrantAnswer::of(&Row::<Read>::stored(wall, node, Operation::Move, scope))).map_err(|why| format!("the grant is no JSON: {why}"))?;
    let want = json!([
        {"clause": "kind", "kind": "Note", "fields": [], "measure": null, "atMost": null},
        {"clause": "fields", "kind": null, "fields": [attribute.to_string()], "measure": null, "atMost": null},
        {"clause": "moves", "kind": null, "fields": [], "measure": measure.to_string(), "atMost": 500},
    ]);
    if field(&shown, "scope")? == &want && field(&shown, "open")?.as_bool() == Some(false) && text(&shown, "operation")? == "move" {
        Ok(())
    } else {
        Err(format!("the scope: want {want}, got {shown}"))
    }
}

/// An act refused for no grant at all records that it used none, and its outcome leaves the grant out.
#[test]
fn correct_an_act_that_used_no_grant_shows_none() -> Result<(), String> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let nothing = scene.client.act_body(&scene.server, &with(body("names nothing to do"), "reads", json!([]))?, Operation::State)?;
    let transaction = match nothing.body.get("transaction").and_then(Value::as_str) {
        Some(transaction) if nothing.status == 409 => base::id::parse(transaction).map_err(|refused| format!("{refused:?}"))?,
        Some(_) | None => return Err(format!("an act that names nothing: want a recorded refusal, got {nothing:?}")),
    };
    let read = scene.client.get(&scene.server, &Ask::of(wall, &format!("outcomes/{transaction}"), Asked::Outcome, transaction)?)?;
    let answer = read.answered("the refused act's outcome")?;
    if text(answer, "outcome")? == "refused" && field(answer, "code")?.is_string() && answer.get("grant").is_none() && list(answer, "facts")?.is_empty() && field(answer, "operation")? == &Value::Null {
        Ok(())
    } else {
        Err(format!("an act that names nothing: want it refused with its code, no grant, no fact and no operation, got {answer}"))
    }
}
