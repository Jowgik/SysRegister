//! The list routes under one narrow read grant: a list by kind and a list by node hold each listed unit to the grant's reach, so a
//! unit the grant does not reach is not listed (docs/defects.md row 7; founder-rulings.md, the 2026-11-29 lines, his "yes to three"),
//! and a read by an agent holding no read grant is refused with the node unit's `NotGranted` (JG1032) at 403.

use crate::setup::{Ask, Narrow, NOTE};
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::Value;
use support::failure::Failure;

/// The read of the units of the kind `name`.
fn units_of(wall: Uuid, name: &str) -> Result<Ask, Failure> {
    Ok(Ask::signing(wall, format!("/v1/walls/{wall}/units?kind={name}"), Asked::Units.named(wall, name)?))
}

/// The read of the members of `node`.
fn members_of(wall: Uuid, node: Uuid) -> Result<Ask, Failure> {
    Ask::of(wall, &format!("nodes/{node}/members"), Asked::Members, node)
}

/// The unit each entry of a `units` answer lists, in its order.
fn listed(answer: &Value) -> Result<Vec<String>, Failure> {
    answer.get("units").and_then(Value::as_array).ok_or_else(|| Failure::missing("units", answer))?.iter().map(|unit| unit.get("unit").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("unit", unit))).collect()
}

/// The member each entry of a `members` answer lists, in its order.
fn members(answer: &Value) -> Result<Vec<String>, Failure> {
    answer.get("members").and_then(Value::as_array).ok_or_else(|| Failure::missing("members", answer))?.iter().map(|member| member.get("member").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("member", member))).collect()
}

/// The first agent's narrow grant opens one attribute over the units it owns: a list by kind shows only its own notes, and a list by
/// node shows only its own member, never the second agent's.
#[test]
fn correct_a_list_under_a_narrow_grant_shows_only_the_units_it_reaches() -> Result<(), Failure> {
    let scene = Narrow::built()?;
    let wall = scene.client.wall;
    let notes = scene.client.get(&scene.server, &units_of(wall, NOTE)?)?;
    let mut got = listed(notes.answered("the notes of the kind")?)?;
    got.sort();
    let mut want: Vec<String> = scene.note.iter().map(ToString::to_string).collect();
    want.sort();
    if got != want {
        return Err(Failure::unequal("the notes, the first agent's only", &want, &notes));
    }
    if got.contains(&scene.theirs.to_string()) {
        return Err(Failure::standing("the second agent's note, listed", &[scene.theirs]).within(&notes));
    }
    let held = scene.client.get(&scene.server, &members_of(wall, scene.node)?)?;
    let mut shown_members = members(held.answered("the members of the node")?)?;
    shown_members.sort();
    if shown_members != vec![scene.first.to_string()] {
        return Err(Failure::unequal("the members of the node, the first agent's only", &scene.first, &held));
    }
    if shown_members.contains(&scene.second.to_string()) {
        return Err(Failure::standing("the second agent's member, listed", &[scene.second]).within(&held));
    }
    Ok(())
}

/// The second agent holds `Start` and no read grant: its reads of the units by kind and of the node's members are each refused
/// JG1032, naming nothing it may not read.
#[test]
fn enforced_a_list_with_no_read_grant_is_refused_jg1032() -> Result<(), Failure> {
    let scene = Narrow::built()?;
    let wall = scene.other.wall;
    scene.other.get(&scene.server, &units_of(wall, NOTE)?)?.refused(403, "JG1032", "a list by kind with no read grant")?;
    scene.other.get(&scene.server, &members_of(wall, scene.node)?)?.refused(403, "JG1032", "a list by node with no read grant")
}
