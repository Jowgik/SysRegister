//! Puts the kinds in the order a deploy declares them.

use crate::definitions::Fault;
use crate::definitions::compiled::Compiled;
use crate::definitions::declared::Declared;
use crate::definitions::refused::Refused;
use std::collections::{BTreeMap, BTreeSet};
use unit::membership::{Direction, Membership};
use unit::shelf::{Body, Class as KindClass};

impl Compiled {
    /// The kinds in the order the deploy declares them and moves a wall to them: every Operation kind first, then the rest by their
    /// rank, each rank in the file's order, then every Trigger kind. An operation's version is declared before a trigger whose call
    /// pins to it, and a wall's move to a trigger kind is judged when the kind it follows and the operation it calls are already in
    /// force there (`engine::timed::Timed::moved_under`). A nested kind ranks above the kinds it nests (`ranked`), so it is declared
    /// and moved to after its inner kind, whatever order the file lists them in, and its inner kind is in force when it is judged
    /// (`engine::kind_rules::WallKinds::inner_held`, JG1354).
    pub fn in_deploy_order(&self) -> impl Iterator<Item = &Declared> {
        let operations = self.kinds.iter().filter(|kind| kind.class() == KindClass::Operation);
        let mut rest: Vec<(usize, &Declared)> = self.ranks.iter().copied().zip(self.kinds.iter()).filter(|(_rank, kind)| kind.class() != KindClass::Operation && kind.class() != KindClass::Trigger).collect();
        // A stable sort: the kinds of one rank keep the file's order.
        rest.sort_by_key(|(rank, _kind)| *rank);
        let triggers = self.kinds.iter().filter(|kind| kind.class() == KindClass::Trigger);
        operations.chain(rest.into_iter().map(|(_rank, kind)| kind)).chain(triggers)
    }
}

/// What a kind nests, as its body states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nests {
    /// No kind: a flat membership kind, or a kind of another class.
    Nothing,
    /// The kind of its inner node: a nested membership kind.
    Inner(String),
}

impl Nests {
    /// What `kind` nests, read from its own body by the membership codec: a nested membership kind names the kind of its inner node;
    /// a flat one, and a kind of every other class, nests none.
    ///
    /// # Errors
    /// The membership unit's own refusal of the body, whole.
    fn of(kind: &Declared) -> Result<Self, Fault> {
        match kind.class() {
            KindClass::Membership => match <Membership as Body>::get(&mut kind.body()).map_err(Fault::Kind)?.direction() {
                Direction::Flat => Ok(Self::Nothing),
                Direction::Nested(inner) => Ok(Self::Inner(inner)),
            },
            KindClass::Entity | KindClass::Operation | KindClass::Transaction | KindClass::Agent | KindClass::Trigger => Ok(Self::Nothing),
        }
    }
}

/// Each kind's rank among `kinds`, in their order: how many kinds of the file its chain of inner kinds holds, itself included. A kind
/// that nests none ranks 1; a nested kind whose inner kind the file declares ranks one above it. A chain ends at a kind that nests
/// none, or at an inner kind the file does not declare: that kind is the project's or nowhere, and the engine judges it where the
/// nested kind is carried (JG1354). `text` is the file's text, which the refusal takes its line from.
///
/// # Errors
/// `NestingCycle` (JG1631) on the first kind of the file whose chain comes back to a kind already in it, named at that kind's
/// membership part; the membership unit's own refusal of a body, whole.
pub(super) fn ranked(kinds: &[Declared], text: &str) -> Result<Vec<usize>, Refused> {
    let mut nests: BTreeMap<&str, String> = BTreeMap::new();
    for kind in kinds {
        match Nests::of(kind).map_err(|fault| Refused::new(fault, 1, &format!("kinds.{}.membership", kind.name())).lined(text, &[kind.name(), "membership"]))? {
            Nests::Nothing => {}
            Nests::Inner(inner) => {
                let _first = nests.insert(kind.name(), inner);
            }
        }
    }
    let declared: BTreeSet<&str> = kinds.iter().map(Declared::name).collect();
    let mut ranks = Vec::with_capacity(kinds.len());
    for kind in kinds {
        let mut chain: BTreeSet<&str> = BTreeSet::from([kind.name()]);
        let mut at = kind.name();
        while let Some(inner) = nests.get(at) {
            if !declared.contains(inner.as_str()) {
                break;
            }
            if !chain.insert(inner.as_str()) {
                return Err(Refused::new(Fault::NestingCycle, 1, &format!("kinds.{inner}.membership")).lined(text, &[inner, "membership"]));
            }
            at = inner.as_str();
        }
        ranks.push(chain.len());
    }
    Ok(ranks)
}

#[cfg(test)]
mod tests {
    use crate::definitions::{Declared, Definitions, Fault, Refused};
    use crate::names::Names;
    use serde_json::{Value, json};
    use support::failure::Failure;

    /// A membership kind named `name` whose direction is `direction`: `"flat"`, or `{"nested": "<the inner kind>"}`.
    fn node(name: &str, direction: &Value) -> Value {
        json!({
            "name": name, "atom": "membership", "access": "open", "state": "status", "first": "open", "steps": [],
            "facts": [{"name": "status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}}],
            "membership": {
                "node_states": ["open"], "member_states": ["open"], "member_kinds": ["Person"],
                "counts": [{"node_state": "open", "member_state": "open", "per_node": {"type": "any"}, "per_member": {"type": "any"}}],
                "pairs": "any", "duplicates": "allowed", "direction": direction
            }
        })
    }

    fn nested(inner: &str) -> Value {
        json!({"nested": inner})
    }

    /// The deploy order of the file of `kinds`, or its refusal.
    fn ordered(kinds: &[Value]) -> Result<Result<Vec<String>, Refused>, Failure> {
        let text = serde_json::to_string_pretty(&json!({"kinds": kinds}))?;
        let parsed = Definitions::parse(&text)?;
        Ok(parsed.compile(&Names::of(base::id::issue()), &text).map(|compiled| compiled.in_deploy_order().map(Declared::name).map(String::from).collect()))
    }

    /// A nested kind the file lists before the kinds it nests is declared after them, at any depth, and the kinds of one rank keep the
    /// file's order.
    #[test]
    fn correct_a_nested_kind_listed_before_its_inner_kind_is_declared_after_it() -> Result<(), Failure> {
        let kinds = [node("Pair", &nested("Crew")), node("Crew", &nested("Team")), node("Loose", &json!("flat")), node("Team", &json!("flat"))];
        match ordered(&kinds)? {
            Ok(order) if order == ["Loose", "Team", "Crew", "Pair"] => Ok(()),
            other => Err(Failure::unequal("the deploy order", &["Loose", "Team", "Crew", "Pair"], &other)),
        }
    }

    /// Two nested kinds that nest each other, and a kind that nests itself, are refused `NestingCycle` (JG1631) at the kind the ring
    /// comes back to.
    #[test]
    fn enforced_a_ring_of_nested_kinds_is_refused_jg1631() -> Result<(), Failure> {
        for (kinds, at) in [(vec![node("Pair", &nested("Crew")), node("Crew", &nested("Pair"))], "kinds.Pair.membership"), (vec![node("Pair", &nested("Pair"))], "kinds.Pair.membership")] {
            match ordered(&kinds)? {
                Err(refused) if refused.fault() == Fault::NestingCycle && refused.code() == "JG1631" && refused.field() == at && refused.line() > 1 => {}
                other => return Err(Failure::unequal("the refusal of a ring, at its field", &(Fault::NestingCycle, at), &other)),
            }
        }
        Ok(())
    }

    /// A nested kind whose inner kind the file does not declare compiles: the project may hold the inner kind, and the engine judges
    /// it where the nested kind is carried (JG1354).
    #[test]
    fn correct_a_nested_kind_whose_inner_kind_the_file_does_not_declare_is_left_to_the_engine() -> Result<(), Failure> {
        match ordered(&[node("Pair", &nested("Crew"))])? {
            Ok(order) if order == ["Pair"] => Ok(()),
            other => Err(Failure::unequal("the deploy order", &["Pair"], &other)),
        }
    }
}
