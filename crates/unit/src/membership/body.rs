//! A membership kind as the body of a kind version.

use crate::access::Access;
use crate::membership::count::Count;
use crate::membership::direction::{Direction, DirectionCase};
use crate::membership::duplicates::Duplicates;
use crate::membership::kind::Membership;
use crate::membership::member_kinds::MemberKinds;
use crate::membership::pairs::Pairs;
use crate::membership::top::Top;
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use crate::shelf::{Body, Class};
use base::codec::{Put, Take};
use std::collections::BTreeMap;

impl Body for Membership {
    const CLASS: Class = Class::Membership;

    fn put(&self, out: &mut Vec<u8>) {
        out.number(self.access.number());
        // The state's attribute first; every fact with its mark, the state's among them, after the rules.
        out.id(self.state);
        out.count(self.node_states.len());
        for state in &self.node_states {
            out.text(state);
        }
        out.count(self.member_states.len());
        for state in &self.member_states {
            out.text(state);
        }
        // The rules are keyed by (node state, member state), so their order is the order of the two state lists above, and
        // `declared` holds one for every pair and none for another: each is written, read back in the same order by `get`.
        for (per_node, per_member) in self.rules.values() {
            per_node.put(out);
            per_member.put(out);
        }
        out.number(self.direction.number());
        // A nested kind's inner kind follows its number; a flat kind writes the number alone, the bytes it always wrote.
        match &self.direction {
            Direction::Flat => {}
            Direction::Nested(inner) => out.text(inner),
        }
        out.number(self.pairs.number());
        out.number(self.duplicates.number());
        out.count(self.facts.len());
        for (attribute, mark) in &self.facts {
            out.id(*attribute);
            out.number(mark.number());
        }
        self.node_rules.put(out);
        // The member kinds come last and only when declared, so a kind that names none writes the bytes it always wrote.
        match &self.member_kinds {
            MemberKinds::Undeclared => {}
            MemberKinds::Declared(kinds) => {
                out.count(kinds.len());
                for kind in kinds {
                    out.text(kind);
                }
            }
        }
    }

    /// A node's members join across acts (ADR 0004; founder-rulings.md#atoms-and-units), so its size is not bounded by one
    /// act. One act of the kind begins a node with one member or joins one member, so it asks one membership; this check
    /// holds the one contradiction a body can state: a pair of states whose node side requires at least one what its member
    /// side allows at most none of, or the reverse, is `DesignInconsistent` and no act could realize the kind. `declared`
    /// calls it, so the declaration and the decode are held by the same door, and the pair rule is held by `pairs_once`.
    /// That one such act fits is proven at compile time by the `shelf` proofs.
    fn satisfiable(&self) -> Result<(), Refusal> {
        let contradicts = self.rules.values().any(|(per_node, per_member)| {
            (per_node.lowest() >= 1 && per_member.highest() == Top::AtMost(0)) || (per_member.lowest() >= 1 && per_node.highest() == Top::AtMost(0))
        });
        if contradicts {
            return Err(Refusal::DesignInconsistent);
        }
        Ok(())
    }

    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let access = Access::from_number(input.number()?)?;
        let state = input.id()?;
        let read = |input: &mut T| -> Result<Vec<String>, Refusal> {
            let count = input.count()?;
            let mut states = Vec::new();
            for _each in 0..count {
                states.push(input.text()?.to_owned());
            }
            Ok(states)
        };
        let node_states = read(input)?;
        let member_states = read(input)?;
        let (node_refs, member_refs): (Vec<&str>, Vec<&str>) = (node_states.iter().map(String::as_str).collect(), member_states.iter().map(String::as_str).collect());
        let mut counts = Vec::new();
        for node in &node_refs {
            for member in &member_refs {
                counts.push((*node, *member, Count::get(input)?, Count::get(input)?));
            }
        }
        let direction = match DirectionCase::from_number(input.number()?)? {
            DirectionCase::Flat => Direction::Flat,
            DirectionCase::Nested => Direction::Nested(input.text()?.to_owned()),
        };
        let pairs = Pairs::from_number(input.number()?)?;
        let duplicates = Duplicates::from_number(input.number()?)?;
        let mut facts = BTreeMap::new();
        for _each in 0..input.count()? {
            let attribute = input.id()?;
            if facts.insert(attribute, Sensitivity::taken::<T>(input.number()?)?).is_some() {
                return Err(Refusal::AttributeRepeated);
            }
        }
        // The state's own fact is among the facts of every kind (`stating`); a body without it is no kind's.
        let state_mark = facts.remove(&state).ok_or(Refusal::BodyMalformed)?;
        let mut stating = Self::stating(state, state_mark, access, &node_refs, &member_refs, direction)?;
        for (node, member, per_node, per_member) in counts {
            stating = stating.rule(node, member, per_node, per_member)?;
        }
        let kind = stating.declared()?;
        let paired = match pairs {
            Pairs::Any => kind,
            Pairs::Once => kind.pairs_once(),
        };
        let mut whole = match duplicates {
            Duplicates::Allowed => paired,
            Duplicates::Refused => paired.no_duplicate_nodes(),
        };
        // The state's attribute was taken out above, and the map read holds each attribute once, so none is held twice here.
        whole.facts.extend(facts);
        let mut kept = Rules::none(Over::Node);
        Rules::get(input, |rule| kept.declare(&whole.facts, rule))?;
        whole.node_rules = kept;
        if input.ended() {
            return Ok(whole);
        }
        let mut kinds: Vec<String> = Vec::new();
        for _each in 0..input.count()? {
            kinds.push(input.text()?.to_owned());
        }
        let named_kinds: Vec<&str> = kinds.iter().map(String::as_str).collect();
        whole.of_member_kinds(&named_kinds)
    }
}

#[cfg(test)]
mod tests {
    use super::{Count, Direction, Duplicates, Membership, Pairs};
    use crate::access::Access;
    use crate::refusal::Refusal;
    use crate::rules::{Over, Rules};
    use crate::shelf::Body;
    use base::id;
    use std::collections::{BTreeMap, BTreeSet};
    use support::failure::Failure;

    /// A body whose one rule says the node side needs at least one member the member side allows at most none of: no act
    /// could realize it. `satisfiable` is the one door that refuses it, the declaration door among its callers.
    #[test]
    fn correct_a_body_whose_rule_contradicts_is_refused_by_satisfiable() -> Result<(), Failure> {
        let mut rules = BTreeMap::new();
        let _none_before = rules.insert((String::from("open"), String::from("member")), (Count::at_least(1), Count::at_most(0)));
        let body = Membership {
            node_states: BTreeSet::from([String::from("open")]),
            member_states: BTreeSet::from([String::from("member")]),
            rules,
            pairs: Pairs::Any,
            duplicates: Duplicates::Allowed,
            direction: Direction::Flat,
            state: id::issue(),
            facts: BTreeMap::new(),
            node_rules: Rules::none(Over::Node),
            access: Access::Open,
            member_kinds: super::MemberKinds::Undeclared,
        };
        match body.satisfiable() {
            Err(Refusal::DesignInconsistent) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::DesignInconsistent, &other)),
        }
    }
}
