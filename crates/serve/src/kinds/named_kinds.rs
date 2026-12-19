//! The kinds a kind version names: what it depends on.

use super::answers::KindNamedAnswer;
use engine::kind_rules::kinds::Held;
use operators::rule::{Condition, Filter, Operand, Rule};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use unit::membership::MemberKinds;
use unit::operations::Bound;
use unit::triggers::Origin;

/// The kinds the kind version `held` names, by name, each with every way it names it, once each, in the order the kind's body holds them,
/// read through its class's own accessors.
#[must_use]
pub fn named_kinds(held: &Held) -> BTreeMap<&str, Vec<&'static str>> {
    let mut named = BTreeMap::new();
    match held {
        Held::Agent(_) | Held::Transaction(_) => {}
        Held::Entity(kind) => {
            for (_field, link) in kind.body().links().each() {
                add(&mut named, link.target(), "link");
                add(&mut named, link.through(), "link_node");
            }
        }
        Held::Membership(kind) => {
            match kind.body().member_kinds() {
                MemberKinds::Undeclared => {}
                MemberKinds::Declared(kinds) => {
                    for member in kinds {
                        add(&mut named, member, "member");
                    }
                }
            }
            for rule in kind.body().node_rules().each() {
                add_rule(&mut named, rule);
            }
        }
        Held::Operation(kind) => {
            for (_parameter, unit) in kind.body().unit_parameters() {
                add(&mut named, unit, "parameter");
            }
            for step in kind.body().steps() {
                match step {
                    Bound::Start { kind, .. } => add(&mut named, kind, "start"),
                    Bound::Join { kind, .. } => add(&mut named, kind, "join"),
                    Bound::Path { .. } | Bound::State { .. } | Bound::Retract { .. } | Bound::Leave { .. } => {}
                }
            }
        }
        Held::Trigger(kind) => match kind.body().origin() {
            Origin::Signed => {}
            Origin::Scheduled { follows, due: _, calls } | Origin::Reacting { follows, calls } => {
                add(&mut named, follows, "follows");
                add(&mut named, calls.operation(), "calls");
            }
        },
    }
    named
}

/// The kinds the kind version `held` names as the route shows them, in the order of their names.
#[must_use]
pub fn named_shown(held: &Held) -> Vec<KindNamedAnswer> {
    named_kinds(held).into_iter().map(|(name, ways)| KindNamedAnswer { kind: String::from(name), by: ways.into_iter().map(String::from).collect() }).collect()
}

/// The kind `name`, named by `way`, among `named`.
fn add<'k>(named: &mut BTreeMap<&'k str, Vec<&'static str>>, name: &'k str, way: &'static str) {
    match named.entry(name) {
        Entry::Vacant(vacant) => {
            let _first = vacant.insert(vec![way]);
        }
        Entry::Occupied(mut held) => {
            if !held.get().contains(&way) {
                held.get_mut().push(way);
            }
        }
    }
}

/// The kinds the sides of `rule` read members of, among `named`.
fn add_rule<'k>(named: &mut BTreeMap<&'k str, Vec<&'static str>>, rule: &'k Rule) {
    add_operand(named, rule.left());
    add_operand(named, rule.right());
}

/// The kinds `operand` reads members of, among `named`.
fn add_operand<'k>(named: &mut BTreeMap<&'k str, Vec<&'static str>>, operand: &'k Operand) {
    match operand {
        Operand::Count(filter) | Operand::Fold { filter, .. } => add_filter(named, filter),
        Operand::Check(rule) => add_rule(named, rule),
        Operand::Fact { .. }
        | Operand::Identity(_)
        | Operand::ActTime
        | Operand::Constant(_)
        | Operand::Span { .. }
        | Operand::Present { .. }
        | Operand::Stated(_)
        | Operand::ActAgent
        | Operand::AgentOfEarlier { .. }
        | Operand::Holding { .. }
        | Operand::Bounds { .. } => {}
    }
}

/// The one kind `filter` keeps, when it keeps one, among `named`.
fn add_filter<'k>(named: &mut BTreeMap<&'k str, Vec<&'static str>>, filter: &'k Filter) {
    match filter.kind() {
        Condition::Any => {}
        Condition::Only { 0: name, .. } => add(named, name, "rule"),
    }
}
