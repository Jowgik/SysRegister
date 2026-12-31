//! A graph read's tree (ADR 0019; `contract::graph`): each refusal beside its good case, all before any row is read. An undeclared
//! kind (JG1633), an undeclared fact (JG1634), an undeclared hop (JG1635) and a tree over the read ceiling (JG1636). No assert macro
//! (clippy.toml): each test returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use contract::graph::{Declared, Tree, DEPTH};
use contract::refusal::Refusal;
use engine::kind_rules::kinds::held::Held;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use support::failure::Failure;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

/// The kinds a wall holds: the entity kind `note` (a state and a `title`), the membership kind `shelf` that admits notes, and the
/// membership kind `drawer` that admits none of them.
struct Kinds {
    held: BTreeMap<String, Held>,
    title: Uuid,
}

impl Kinds {
    fn new() -> Result<Self, Failure> {
        let project = id::issue();
        let (state, title) = (id::issue(), id::issue());
        let note = Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(title, Sensitivity::NotSensitive))?;
        let admitting = |admits: &[&str]| -> Result<Membership, unit::refusal::Refusal> {
            Membership::stating(id::issue(), Sensitivity::NotSensitive, Access::Open, &["open"], &["active"], Direction::Flat)
                .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
                .and_then(unit::membership::Stating::declared)
                .and_then(|kind| kind.of_member_kinds(admits))
        };
        let mut held = BTreeMap::new();
        let _note = held.insert(String::from("note"), Held::Entity(Shelf::<Entity>::of(project).declared("note", note)?.1));
        let _shelf = held.insert(String::from("shelf"), Held::Membership(Shelf::<Membership>::of(project).declared("shelf", admitting(&["note"])?)?.1));
        let _drawer = held.insert(String::from("drawer"), Held::Membership(Shelf::<Membership>::of(project).declared("drawer", admitting(&["pen"])?)?.1));
        Ok(Self { held, title })
    }

    /// The tree of `body`, under the ceiling and held to these kinds.
    fn declared(&self, body: &Value) -> Result<Declared, Refusal> {
        let bytes = serde_json::to_vec(body).map_err(|_unwritten| Refusal::BodyNotJson)?;
        Tree::parse(&bytes)?.bounded()?.declared(|name| self.held.get(name))
    }
}

/// `tree` must be refused with `code`, and `good` beside it must pass.
#[track_caller]
fn refused_beside(kinds: &Kinds, tree: &Value, code: &str, good: &Value, what: &str) -> Result<(), Failure> {
    match kinds.declared(tree) {
        Err(refusal) if refusal.code() == code => {}
        other => return Err(Failure::unequal("the refusal's code", code, &other).within(what)),
    }
    match kinds.declared(good) {
        Ok(_declared) => Ok(()),
        Err(refusal) => Err(Failure::from(refusal).within("the good case beside it").within(what)),
    }
}

/// A walk from a unit of `kind` to the nodes of `shelf` it stands in and on to their members of `member`.
fn walk(kind: &str, facts: &[Uuid], shelf: &str, member: &str, hop: &str) -> Value {
    let facts: Vec<String> = facts.iter().map(Uuid::to_string).collect();
    json!({"by": "unit", "unit": id::issue().to_string(), "kind": kind, "facts": facts, "hops": [
        {"hop": "nodes", "kind": shelf, "limit": 10_i64,"hops": [
            {"hop": hop, "kind": member, "limit": 10_i64,"facts": [], "hops": []}
        ]}
    ]})
}

#[test]
fn correctness_an_undeclared_kind_is_refused_beside_a_declared_one() -> Result<(), Failure> {
    let kinds = Kinds::new()?;
    let good = walk("note", &[kinds.title], "shelf", "note", "members");
    refused_beside(&kinds, &walk("letter", &[], "shelf", "note", "members"), "JG1633", &good, "a root of a kind the wall does not hold")?;
    refused_beside(&kinds, &walk("note", &[], "note", "note", "members"), "JG1633", &good, "a nodes hop naming an entity kind")
}

#[test]
fn correctness_an_undeclared_fact_is_refused_beside_a_declared_one() -> Result<(), Failure> {
    let kinds = Kinds::new()?;
    let good = walk("note", &[kinds.title], "shelf", "note", "members");
    refused_beside(&kinds, &walk("note", &[id::issue()], "shelf", "note", "members"), "JG1634", &good, "a fact the note kind does not declare")
}

#[test]
fn correctness_an_undeclared_hop_is_refused_beside_a_declared_one() -> Result<(), Failure> {
    let kinds = Kinds::new()?;
    let good = walk("note", &[kinds.title], "shelf", "note", "members");
    // A hop the graph does not hold.
    refused_beside(&kinds, &walk("note", &[], "shelf", "note", "friends"), "JG1635", &good, "a hop the graph does not hold")?;
    // A hop of a node under a unit.
    let under_unit = json!({"by": "unit", "unit": id::issue().to_string(), "kind": "note", "facts": [], "hops": [{"hop": "members", "kind": "note", "limit": 1_i64,"facts": [], "hops": []}]});
    refused_beside(&kinds, &under_unit, "JG1635", &good, "a members hop under a unit")?;
    // A node kind that does not admit the unit's kind.
    refused_beside(&kinds, &walk("note", &[], "drawer", "note", "members"), "JG1635", &good, "a nodes hop to a kind that admits no note")
}

#[test]
fn correctness_a_tree_over_the_ceiling_is_refused_before_any_row_beside_one_within_it() -> Result<(), Failure> {
    let kinds = Kinds::new()?;
    // 10 units, each in up to 10 nodes, each with up to 20 members: 10 + 100 + 2,000 rows, over 2,000 in all.
    let over = json!({"by": "kind", "kind": "note", "limit": 10_i64,"facts": [], "hops": [
        {"hop": "nodes", "kind": "shelf", "limit": 10_i64,"hops": [{"hop": "members", "kind": "note", "limit": 20_i64,"facts": [], "hops": []}]}
    ]});
    let within = json!({"by": "kind", "kind": "note", "limit": 10_i64,"facts": [], "hops": [
        {"hop": "nodes", "kind": "shelf", "limit": 10_i64,"hops": [{"hop": "members", "kind": "note", "limit": 18_i64,"facts": [], "hops": []}]}
    ]});
    refused_beside(&kinds, &over, "JG1636", &within, "a tree over 2,000 rows in all")?;
    // One hop over 200 rows.
    let wide = json!({"by": "kind", "kind": "note", "limit": 201_i64,"facts": [], "hops": []});
    let full = json!({"by": "kind", "kind": "note", "limit": 200_i64,"facts": [], "hops": []});
    refused_beside(&kinds, &wide, "JG1636", &full, "one hop over 200 rows")?;
    // Deeper than 8 hops: a unit, then nodes and members in turn.
    let mut deep = json!({"hop": "members", "kind": "note", "limit": 1_i64,"facts": [], "hops": []});
    let mut hops = 1;
    while hops <= DEPTH {
        let nodes = json!({"hop": "nodes", "kind": "shelf", "limit": 1_i64,"hops": [deep]});
        deep = json!({"hop": "members", "kind": "note", "limit": 1_i64,"facts": [], "hops": [nodes]});
        hops = hops.checked_add(2).ok_or_else(|| Failure::overflow("the count of hops"))?;
    }
    let deeper = json!({"by": "node", "node": id::issue().to_string(), "kind": "shelf", "hops": [deep]});
    let shallow = json!({"by": "node", "node": id::issue().to_string(), "kind": "shelf", "hops": [{"hop": "members", "kind": "note", "limit": 1_i64,"facts": [], "hops": [{"hop": "nodes", "kind": "shelf", "limit": 1_i64,"hops": []}]}]});
    refused_beside(&kinds, &deeper, "JG1636", &shallow, "a tree deeper than 8 hops")
}
