//! The links of the definitions file (ADR 0004; founder-rulings.md#place, 2026-12-01, "yes. put an agent on it", to "may the link be
//! declared on the kind in the definitions file (a field naming its target kind and node kind) ..."): a Sale links to a Vehicle and a
//! Buyer through a Deal, each a field of the Sale. The kind's body is made by the unit crate's own door, and every link the file
//! writes wrongly is refused with its own code, line and field. Tests use no assert macro (clippy.toml).

use base::id;
use contract::definitions::{Definitions, Fault};
use contract::names::Names;
use serde_json::{Value, json};
use support::failure::Failure;
use unit::records::Entity;
use unit::shelf::Stored;

fn status() -> Value {
    json!({"name": "status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}})
}

/// An entity kind named `name` that writes `links`, or none when `links` is null.
fn entity(name: &str, links: &Value) -> Value {
    let mut kind = json!({"name": name, "atom": "entity", "access": "open", "state": "status", "first": "open", "steps": [], "facts": [status()]});
    if let Value::Object(fields) = &mut kind
        && !links.is_null()
    {
        let _none = fields.insert(String::from("links"), links.clone());
    }
    kind
}

/// The Deal node kind, naming `members` among its member kinds.
fn deal(members: &Value) -> Value {
    json!({
        "name": "Deal", "atom": "membership", "access": "open", "state": "status", "first": "open", "steps": [], "facts": [status()],
        "membership": {
            "node_states": ["open"], "member_states": ["open"], "member_kinds": members,
            "counts": [{"node_state": "open", "member_state": "open", "per_node": {"type": "any"}, "per_member": {"type": "any"}}],
            "pairs": "any", "duplicates": "allowed", "direction": "flat"
        }
    })
}

fn links() -> Value {
    json!([
        {"field": "vehicle", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true},
        {"field": "buyer", "kind": "Buyer", "through": "Deal", "state": "open", "required": false}
    ])
}

/// The file of a Sale with `links`, a Vehicle, a Buyer and a Deal naming `members`.
fn text(links: &Value, members: &Value) -> Result<String, Failure> {
    let file = json!({"kinds": [entity("Sale", links), entity("Vehicle", &Value::Null), entity("Buyer", &Value::Null), deal(members)]});
    Ok(serde_json::to_string_pretty(&file)?)
}

fn refusal(links: &Value, members: &Value) -> Result<contract::definitions::Refused, Failure> {
    let written = text(links, members)?;
    Definitions::parse(&written).err().ok_or_else(|| Failure::missing("refusal of a wrong link", &written))
}

fn sale_bytes(written: &str) -> Result<(String, Vec<u8>), Failure> {
    let parsed = Definitions::parse(written)?;
    // One project for every compile of this file, so the attribute ids, and with them the bytes, are the same from one compile to the next.
    let compiled = parsed.compile(&Names::of(id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0e01)), written)?;
    let kind = compiled.kinds().iter().find(|kind| kind.name() == "Sale").ok_or_else(|| Failure::missing("kind", "Sale"))?;
    Ok((String::from(kind.name()), kind.body().to_vec()))
}

fn sale(bytes: &[u8]) -> Result<Entity, Failure> {
    match Stored::of(1, "Sale", 1, bytes)? {
        Stored::Entity(version) => Ok(version.body().clone()),
        Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_) => Err(Failure::missing("entity", "Sale")),
    }
}

fn members() -> Value {
    json!(["Sale", "Vehicle", "Buyer"])
}

#[test]
fn correct_the_links_a_kind_writes_are_sealed_in_its_body_and_read_back_by_field() -> Result<(), Failure> {
    let (_name, bytes) = sale_bytes(&text(&links(), &members())?)?;
    let kind = sale(&bytes)?;
    let vehicle = kind.links().of("vehicle").map(|link| (link.target().to_owned(), link.through().to_owned(), link.need() == base::fact::Need::Required));
    let buyer = kind.links().of("buyer").map(|link| (link.target().to_owned(), link.through().to_owned(), link.need() == base::fact::Need::Required));
    let got = (vehicle, buyer);
    let want = (Some((String::from("Vehicle"), String::from("Deal"), true)), Some((String::from("Buyer"), String::from("Deal"), false)));
    if got == want { Ok(()) } else { Err(Failure::unequal("the Sale's links, sealed", &want, &got)) }
}

#[test]
fn compatible_a_kind_that_writes_no_link_or_an_empty_list_keeps_the_bytes_it_always_had() -> Result<(), Failure> {
    let written_none = text(&Value::Null, &members())?;
    let written_empty = text(&json!([]), &members())?;
    let (_n, none) = sale_bytes(&written_none)?;
    let (_m, empty) = sale_bytes(&written_empty)?;
    let (_k, linked) = sale_bytes(&text(&links(), &members())?)?;
    if none == empty && linked.starts_with(&none) && linked.len() > none.len() && sale(&none)?.links().is_empty() { Ok(()) } else { Err(Failure::unequal("the bytes of a kind with no link", &none, &(empty, linked))) }
}

#[test]
fn correct_a_target_that_is_no_kind_of_the_file_is_refused_jg1553_with_line_and_field() -> Result<(), Failure> {
    let wrong = json!([{"field": "vehicle", "kind": "Truck", "through": "Deal", "state": "open", "required": true}]);
    let refused = refusal(&wrong, &members())?;
    if refused.fault() == Fault::LinkTargetUnknown && refused.code() == "JG1553" && refused.line() > 1 && refused.field().contains("vehicle") { Ok(()) } else { Err(Failure::unequal("the refusal of an unknown target", &(Fault::LinkTargetUnknown, "JG1553"), &refused)) }
}

#[test]
fn correct_a_node_kind_that_is_no_membership_kind_of_the_file_is_refused_jg1554() -> Result<(), Failure> {
    let wrong = json!([{"field": "vehicle", "kind": "Vehicle", "through": "Buyer", "state": "open", "required": true}]);
    let refused = refusal(&wrong, &members())?;
    if refused.fault() == Fault::LinkNodeKindUnknown && refused.code() == "JG1554" && refused.line() > 1 { Ok(()) } else { Err(Failure::unequal("the refusal of a node kind that is no membership", &(Fault::LinkNodeKindUnknown, "JG1554"), &refused)) }
}

#[test]
fn correct_a_node_kind_that_does_not_name_both_kinds_is_refused_jg1555() -> Result<(), Failure> {
    let without_target = refusal(&links(), &json!(["Sale", "Buyer"]))?;
    let without_kind = refusal(&links(), &json!(["Vehicle", "Buyer"]))?;
    let right = |refused: &contract::definitions::Refused| refused.fault() == Fault::LinkNodeKindMembers && refused.code() == "JG1555";
    if right(&without_target) && right(&without_kind) { Ok(()) } else { Err(Failure::unequal("the refusals of a node kind missing a member kind", "JG1555", &(without_target, without_kind))) }
}

#[test]
fn correct_a_field_named_as_a_fact_of_its_kind_is_refused_jg1552() -> Result<(), Failure> {
    let wrong = json!([{"field": "status", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true}]);
    let refused = refusal(&wrong, &members())?;
    if refused.fault() == Fault::LinkFieldIsFact && refused.code() == "JG1552" { Ok(()) } else { Err(Failure::unequal("the refusal of a link named as a fact", &(Fault::LinkFieldIsFact, "JG1552"), &refused)) }
}

#[test]
fn correct_links_on_a_kind_that_is_no_entity_are_refused() -> Result<(), Failure> {
    let file = json!({"kinds": [entity("Vehicle", &Value::Null), {
        "name": "Deal", "atom": "membership", "access": "open", "state": "status", "first": "open", "steps": [], "facts": [status()], "links": links(),
        "membership": {
            "node_states": ["open"], "member_states": ["open"], "member_kinds": ["Vehicle"],
            "counts": [{"node_state": "open", "member_state": "open", "per_node": {"type": "any"}, "per_member": {"type": "any"}}],
            "pairs": "any", "duplicates": "allowed", "direction": "flat"
        }
    }]});
    let written = serde_json::to_string_pretty(&file)?;
    let refused = Definitions::parse(&written).err().ok_or_else(|| Failure::missing("refusal of links on a membership kind", &written))?;
    if refused.fault() == Fault::ShapeWrong && refused.field().contains("links") { Ok(()) } else { Err(Failure::unequal("the refusal of links on a membership kind", &(Fault::ShapeWrong, "links"), &refused)) }
}

#[test]
fn correct_a_field_written_twice_or_named_badly_is_refused_when_the_file_is_compiled() -> Result<(), Failure> {
    let twice = json!([
        {"field": "vehicle", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true},
        {"field": "vehicle", "kind": "Buyer", "through": "Deal", "state": "open", "required": false}
    ]);
    let bad = json!([{"field": "Vehicle Name", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true}]);
    let compiled = |links: &Value| -> Result<Fault, Failure> {
        let written = text(links, &members())?;
        let parsed = Definitions::parse(&written)?;
        parsed.compile(&Names::of(id::issue()), &written).err().map(|refused| refused.fault()).ok_or_else(|| Failure::missing("refusal of a wrong link", &written))
    };
    let (repeated, malformed) = (compiled(&twice)?, compiled(&bad)?);
    if repeated == Fault::Kind(unit::refusal::Refusal::LinkRepeated) && malformed == Fault::FactNameMalformed { Ok(()) } else { Err(Failure::unequal("the refusals of a field written twice and of a bad name", &(Fault::Kind(unit::refusal::Refusal::LinkRepeated), Fault::FactNameMalformed), &(repeated, malformed))) }
}

#[test]
fn correct_a_state_the_node_kind_does_not_have_is_refused_jg1556_and_the_state_is_sealed_when_it_has_it() -> Result<(), Failure> {
    let wrong = json!([{"field": "vehicle", "kind": "Vehicle", "through": "Deal", "state": "closed", "required": true}]);
    let refused = refusal(&wrong, &members())?;
    let (_name, bytes) = sale_bytes(&text(&links(), &members())?)?;
    let sealed = sale(&bytes)?.links().of("vehicle").map(|link| link.begins().clone());
    let right = refused.fault() == Fault::LinkNodeStateUnknown && refused.code() == "JG1556" && refused.line() > 1 && refused.field().contains("state");
    // Two links of one target kind through one node kind could not be told apart by the node that records them: refused, JG1559; the same
    // target kind through another node kind is two links.
    let twice = json!([
        {"field": "vehicle", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true},
        {"field": "spare", "kind": "Vehicle", "through": "Deal", "state": "open", "required": false}
    ]);
    let ambiguous = refusal(&twice, &members())?;
    if ambiguous.fault() != Fault::LinkAmbiguous || ambiguous.code() != "JG1559" {
        return Err(Failure::missing("refusal of two links of one target and one node kind", &ambiguous));
    }
    if right && sealed == Some(unit::links::Begins::In(String::from("open"))) { Ok(()) } else { Err(Failure::unequal("the refusal of a node state the kind lacks, and the state sealed when it has it", &("JG1556", "open"), &(refused, sealed))) }
}
