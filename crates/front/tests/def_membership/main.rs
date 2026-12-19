//! The membership atom of the definitions file (founder, 2026-11-27: "yes. how would they connect otherwise?"): a Sale, its Vehicle and
//! its Buyer are joined in one node of a kind that names those member kinds; the kind's body is made by the unit crate's own door, and a
//! unit of a kind the node does not name is refused with the engine's code. Tests use no assert macro (clippy.toml).

use base::id::{self, Uuid};
use contract::membership_def::MembershipFile;
use serde_json::{Value, json};
use unit::access::Access;
use unit::membership::{MemberKinds, Membership, Node};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::Body;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// The Deal kind of the scene: a node of one state that holds a Sale, a Vehicle and a Buyer, each in the state `active`.
fn deal() -> Value {
    made(&json!([{"node_state": "open", "member_state": "active", "per_node": {"type": "at_most", "n": 3}, "per_member": {"type": "any"}}]), &json!(["Sale", "Vehicle", "Buyer"]))
}

/// The Deal kind with `counts` as its rules and `member_kinds` as its member kinds.
fn made(counts: &Value, member_kinds: &Value) -> Value {
    json!({
        "node_states": ["open"],
        "member_states": ["active"],
        "member_kinds": member_kinds,
        "counts": counts,
        "pairs": "once",
        "duplicates": "refused",
        "direction": "flat"
    })
}

/// The rule of one node state and one member state, `per_node` the count of members a node holds.
fn rule(member_state: &str, per_node: &Value) -> Value {
    json!([{"node_state": "open", "member_state": member_state, "per_node": per_node, "per_member": {"type": "any"}}])
}

fn file(value: &Value) -> Result<MembershipFile, String> {
    serde_json::from_value(value.clone()).map_err(shown)
}

fn state() -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0d01)
}

fn body(value: &Value) -> Result<Vec<u8>, String> {
    file(value)?.compile(state(), Sensitivity::NotSensitive, Access::Open, &[]).map_err(shown)
}

fn read(bytes: &[u8]) -> Result<Membership, String> {
    let mut input = bytes;
    Membership::get(&mut input).map_err(shown)
}

/// The file's membership part makes the body the unit crate reads back with every part as written.
#[test]
fn correct_a_deal_kind_is_made_by_the_unit_crates_door_and_reads_back_as_written() -> Result<(), String> {
    let kind = read(&body(&deal())?)?;
    let pairs_once = kind.pairs() == unit::membership::Pairs::Once;
    let refused = kind.duplicates() == unit::membership::Duplicates::Refused;
    let named = kind.member_kinds() == &MemberKinds::Declared(["Sale", "Vehicle", "Buyer"].iter().map(|each| (*each).to_owned()).collect());
    let counted = kind.rule("open", "active").is_some_and(|(per_node, per_member)| per_node.lowest() == 0 && per_member.lowest() == 0);
    let listed = file(&deal())?.member_kinds() == ["Sale", "Vehicle", "Buyer"];
    if pairs_once && refused && named && counted && listed { Ok(()) } else { Err(format!("pairs {pairs_once}, duplicates {refused}, member kinds {named}, counts {counted}")) }
}

/// A Sale joined with its Vehicle and its Buyer is one node of three members; a unit of a kind the node does not name is refused JG1348.
#[test]
fn correct_a_sale_joins_its_vehicle_and_buyer_and_a_unit_of_another_kind_is_refused_jg1348() -> Result<(), String> {
    let kind = read(&body(&deal())?)?;
    let (node, sale, vehicle, buyer) = (id::issue(), id::issue(), id::issue(), id::issue());
    let held = std::collections::BTreeMap::from([(node, Node::in_state("open"))]);
    let first = kind.joined(&held, node, sale, "active");
    let held = std::collections::BTreeMap::from([(node, Node::in_state("open").with(sale, "active"))]);
    let second = kind.joined(&held, node, vehicle, "active");
    let held = std::collections::BTreeMap::from([(node, Node::in_state("open").with(sale, "active").with(vehicle, "active"))]);
    let third = kind.joined(&held, node, buyer, "active");
    let kinds = (kind.admits_kind("Sale"), kind.admits_kind("Vehicle"), kind.admits_kind("Buyer"), kind.admits_kind("Invoice"));
    if (first.clone(), second.clone(), third.clone()) == (Ok(()), Ok(()), Ok(())) && kinds ==(Ok(()), Ok(()), Ok(()), Err(Refusal::MemberKindNotDeclared)) && Refusal::MemberKindNotDeclared.code() == "JG1348" {
        Ok(())
    } else {
        Err(format!("the joins {first:?} {second:?} {third:?} and the kinds {kinds:?}"))
    }
}

/// A fourth member is refused by the count rule with the engine's own code.
#[test]
fn correct_a_fourth_member_is_refused_by_the_count_rule_jg1216() -> Result<(), String> {
    let kind = read(&body(&deal())?)?;
    let (node, a, b, c, d) = (id::issue(), id::issue(), id::issue(), id::issue(), id::issue());
    let held = std::collections::BTreeMap::from([(node, Node::in_state("open").with(a, "active").with(b, "active").with(c, "active"))]);
    match kind.joined(&held, node, d, "active") {
        Err(Refusal::NodeSizeWrong) if Refusal::NodeSizeWrong.code() == "JG1216" => Ok(()),
        other => Err(format!("want NodeSizeWrong, got {other:?}")),
    }
}

/// A pair of states with no rule is refused by the unit crate, not by this file.
#[test]
fn correct_a_pair_of_states_with_no_rule_is_refused_jg1241() -> Result<(), String> {
    let missing = made(&json!([]), &json!(["Sale"]));
    match file(&missing)?.compile(state(), Sensitivity::NotSensitive, Access::Open, &[]) {
        Err(Refusal::RuleMissing) => Ok(()),
        other => Err(format!("want RuleMissing, got {other:?}")),
    }
}

/// A count whose low is above its high, a rule over a state the kind does not name and no member kind each have the unit crate's code.
#[test]
fn correct_an_impossible_count_an_unknown_state_and_no_member_kind_are_refused_by_the_unit_crate() -> Result<(), String> {
    let kinds = json!(["Sale"]);
    let impossible = made(&rule("active", &json!({"type": "between", "low": 3, "high": 1})), &kinds);
    let unknown = made(&rule("gone", &json!({"type": "any"})), &kinds);
    let none = made(&rule("active", &json!({"type": "any"})), &json!([]));
    let compile = |value: &Value| file(value).map(|made| made.compile(state(), Sensitivity::NotSensitive, Access::Open, &[]));
    let got = (compile(&impossible)?, compile(&unknown)?, compile(&none)?);
    if got.0 == Err(Refusal::CountImpossible) && got.1 == Err(Refusal::StateUnknown) && got.2 == Err(Refusal::StatesNone) { Ok(()) } else { Err(format!("got {got:?}")) }
}

/// A role is no field of the file: a membership holds none (founder-rulings.md#atoms-and-units), so the file refuses it by name.
#[test]
fn correct_a_role_is_no_field_of_a_membership() -> Result<(), String> {
    let with_role: Value = serde_json::from_str(&deal().to_string().replacen('{', "{\"roles\":[\"owner\"],", 1)).map_err(shown)?;
    match file(&with_role) {
        Err(why) if why.contains("unknown field") && why.contains("roles") => Ok(()),
        other => Err(format!("want an unknown field roles, got {other:?}")),
    }
}

/// The same file makes the same bytes every time (deterministic), and a body made without member kinds is not this one.
#[test]
fn deterministic_the_same_file_makes_the_same_bytes() -> Result<(), String> {
    let (one, two) = (body(&deal())?, body(&deal())?);
    let mut plain = Vec::new();
    let without = read(&one)?;
    let bare = Membership::stating(state(), Sensitivity::NotSensitive, Access::Open, &["open"], &["active"], unit::membership::Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", unit::membership::Count::any(), unit::membership::Count::any()))
        .and_then(unit::membership::Stating::declared)
        .map_err(shown)?;
    bare.put(&mut plain);
    if one == two && one != plain && without.member_kinds() != bare.member_kinds() { Ok(()) } else { Err(String::from("the bytes differ between two runs, or equal a body with no member kinds")) }
}
