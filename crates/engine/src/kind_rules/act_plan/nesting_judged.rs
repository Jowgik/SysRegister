//! Direction by nesting, judged where an act is planned and where a kind is carried (design.md section 3: "Direction without roles:
//! the special member sits in the outer node, the rest in a node nested inside it."; design.md principle 6: the engine enforces what is
//! declared; docs/defects.md row 14, the founder's option C, 2026-12-21: "do C."). The kinds are a person kind, a flat crew kind and a
//! pair kind nested in the crew kind; each act is planned against a standing of what the wall holds (`ActPlan::of`) and judged by the
//! wall's kinds (`WallKinds::judge`), and each refusal sits beside its good case. No assert macro (clippy.toml): each check returns
//! `Result<(), Failure>`.

#[cfg(test)]
mod tests {
    use crate::command::Content;
    use crate::declaration::fact::{FactDeclaration, StatedLimits};
    use crate::kind_rules::act_plan::{ActPlan, AssertedBy, Blocks, InMeasure, Pinning, Standing, Stated};
    use crate::kind_rules::carried::Carried;
    use crate::kind_rules::kinds::{Held, WallKinds};
    use crate::kind_rules::row::Declaration;
    use base::fact::{Fact, FactValue};
    use base::id::{self, Uuid};
    use node::change::Step;
    use node::member::{Atom, Member};
    use record::start::Under;
    use std::collections::{BTreeMap, BTreeSet};
    use support::failure::{Failure, same};
    use unit::access::Access;
    use unit::membership::{Count, Direction, Membership, Stating};
    use unit::records::{Entity, Sensitivity};
    use unit::shelf::{Body, Shelf, Version};

    const PERSON: &str = "person";
    const CREW: &str = "crew";
    const PAIR: &str = "pair";

    /// The kinds of one wall, each stating its state by `state`: the person kind; the flat crew kind, whose node holds at most three
    /// persons; and the pair kind nested in the crew kind, whose outer node holds its special member beside one crew node.
    struct Kinds {
        wall: Uuid,
        state: Uuid,
        person: Version<Entity>,
        crew: Version<Membership>,
        pair: Version<Membership>,
    }

    impl Kinds {
        fn made() -> Result<Self, Failure> {
            let (wall, state) = (id::issue(), id::issue());
            let person = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?;
            let person = Shelf::<Entity>::of(wall).declared(PERSON, person)?.1;
            let crew = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["open"], Direction::Flat)
                .and_then(|stating| stating.rule("open", "open", Count::at_most(3), Count::any()))
                .and_then(Stating::declared)?;
            let crew = Shelf::<Membership>::of(wall).declared(CREW, crew)?.1;
            let pair = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["open"], Direction::Nested(String::from(CREW)))
                .and_then(|stating| stating.rule("open", "open", Count::any(), Count::any()))
                .and_then(Stating::declared)?;
            let pair = Shelf::<Membership>::of(wall).declared(PAIR, pair)?.1;
            Ok(Self { wall, state, person, crew, pair })
        }

        /// The three kinds in force, the inner kind before the nested one.
        fn in_force(&self) -> Result<WallKinds, Failure> {
            let kinds = WallKinds::of(self.wall).declared(&Declaration::of(self.wall, id::issue(), Held::Entity(self.person.clone())))?;
            let kinds = kinds.declared(&Declaration::of(self.wall, id::issue(), Held::Membership(self.crew.clone())))?;
            Ok(kinds.declared(&Declaration::of(self.wall, id::issue(), Held::Membership(self.pair.clone())))?)
        }

        /// The version `version` as the wall declares it as its own project, the state attribute declared.
        fn carried<B: Body>(&self, version: &Version<B>) -> Result<Carried, Failure> {
            let declaration = FactDeclaration::parse(&self.state.to_string(), &StatedLimits::text(1, 1_048_576, crate::declaration::format::every()))?;
            Ok(Carried::declared(self.wall, version, [&declaration])?)
        }
    }

    /// What the wall holds: each unit and node under its kind, each in the state open, and each node's members.
    struct Holding {
        pins: BTreeMap<Uuid, Under>,
        members: BTreeMap<Uuid, BTreeSet<Uuid>>,
        state: Uuid,
        open: FactValue,
    }

    impl Holding {
        fn of(kinds: &Kinds) -> Result<Self, Failure> {
            Ok(Self { pins: BTreeMap::new(), members: BTreeMap::new(), state: kinds.state, open: FactValue::text("open")? })
        }

        /// A person, held.
        fn person(&mut self) -> Result<Uuid, Failure> {
            let unit = id::issue();
            let _none = self.pins.insert(unit, Under::of(PERSON, 1)?);
            Ok(unit)
        }

        /// A node of the kind `kind` holding `members`, held.
        fn node(&mut self, kind: &str, members: &[Uuid]) -> Result<Uuid, Failure> {
            let node = id::issue();
            let _none = self.pins.insert(node, Under::of(kind, 1)?);
            let _no_members = self.members.insert(node, members.iter().copied().collect());
            Ok(node)
        }
    }

    impl Standing for Holding {
        fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated {
            if attribute == self.state && self.pins.contains_key(&unit) { Stated::Holds(self.open.clone()) } else { Stated::NeverStated }
        }

        fn facts_of(&self, unit: Uuid) -> Vec<Fact> {
            if self.pins.contains_key(&unit) { vec![Fact::of(self.state, self.open.clone())] } else { Vec::new() }
        }

        fn pin_of(&self, unit: Uuid) -> Pinning {
            match self.pins.get(&unit) {
                Some(pin) => Pinning::Under(pin.clone()),
                None => Pinning::UnknownUnit,
            }
        }

        fn nodes_pinned(&self, kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
            self.members.iter().filter(|(node, _members)| self.pins.get(node).is_some_and(|pin| pin.name() == kind)).map(|(node, members)| (*node, members.clone())).collect()
        }

        fn units_pinned(&self, kind: &str) -> Vec<Uuid> {
            self.pins.iter().filter(|(unit, pin)| pin.name() == kind && !self.members.contains_key(unit)).map(|(unit, _pin)| *unit).collect()
        }

        fn nodes_holding(&self, unit: Uuid) -> BTreeSet<Uuid> {
            self.members.iter().filter(|(_node, members)| members.contains(&unit)).map(|(node, _members)| *node).collect()
        }

        fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
            AssertedBy::NeverStated
        }

        fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
            InMeasure::NeverOpened
        }

        fn blocks_containing(&self, _unit: Uuid) -> Blocks {
            Blocks::NotBuilt
        }
    }

    /// The code the act that has `member`, a unit of the atom `atom`, join `node` gets: "ok" when it is planned and judged whole.
    fn joined(kinds: &WallKinds, held: &Holding, atom: &Atom, member: Uuid, node: Uuid) -> &'static str {
        let content = Content::new(String::from("a member joins a node"), Vec::new()).stepping(Member::of(atom, member), node, Step::Join);
        match ActPlan::of(&content, held, kinds, 0).and_then(|plan| kinds.judge(&plan)) {
            Ok(()) => "ok",
            Err(cause) => cause.code(),
        }
    }

    #[track_caller]
    fn want(got: &str, wanted: &str, what: &'static str) -> Result<(), Failure> {
        same(what, got, wanted)
    }

    /// A crew node of two persons joins an outer pair node that holds its special member: admitted. Beside it, the same join to an
    /// outer node that already holds two members beside the inner node is refused JG1219.
    #[test]
    fn correct_a_nested_pair_is_admitted_and_two_members_beside_the_inner_node_are_refused_jg1219() -> Result<(), Failure> {
        let kinds = Kinds::made()?;
        let wall = kinds.in_force()?;
        let mut held = Holding::of(&kinds)?;
        let (special, one, two, extra) = (held.person()?, held.person()?, held.person()?, held.person()?);
        let crew = held.node(CREW, &[one, two])?;
        let outer = held.node(PAIR, &[special])?;
        want(joined(&wall, &held, &Atom::Node, crew, outer), "ok", "the crew node joins the outer node beside the special member")?;
        let crowded = held.node(PAIR, &[special, extra])?;
        want(joined(&wall, &held, &Atom::Node, crew, crowded), "JG1219", "the crew node joins an outer node of two members")
    }

    /// The special member inside the inner node is refused JG1219, beside the same join with the special member outside it.
    #[test]
    fn correct_the_special_member_inside_the_inner_node_is_refused_jg1219() -> Result<(), Failure> {
        let kinds = Kinds::made()?;
        let wall = kinds.in_force()?;
        let mut held = Holding::of(&kinds)?;
        let (special, one) = (held.person()?, held.person()?);
        let apart = held.node(CREW, &[one])?;
        let inside = held.node(CREW, &[one, special])?;
        let outer = held.node(PAIR, &[special])?;
        want(joined(&wall, &held, &Atom::Node, apart, outer), "ok", "the inner node without the special member")?;
        want(joined(&wall, &held, &Atom::Node, inside, outer), "JG1219", "the inner node holding the special member")
    }

    /// An outer node that holds no inner node, only units, is refused JG1219, beside the outer node that gains its inner node.
    #[test]
    fn enforced_an_outer_node_with_no_inner_node_is_refused_jg1219() -> Result<(), Failure> {
        let kinds = Kinds::made()?;
        let wall = kinds.in_force()?;
        let mut held = Holding::of(&kinds)?;
        let (special, other, one) = (held.person()?, held.person()?, held.person()?);
        let crew = held.node(CREW, &[one])?;
        let outer = held.node(PAIR, &[special])?;
        want(joined(&wall, &held, &Atom::Node, crew, outer), "ok", "the outer node gains its inner node")?;
        want(joined(&wall, &held, &Atom::Record, other, outer), "JG1219", "the outer node gains a second unit and no inner node")
    }

    /// A person joining the inner node of a directed pair is judged with the outer node in the same act: a new person is admitted, and
    /// the special member joining the inner node in a later act is refused JG1219 whole, though the crew's own counts allow it.
    #[test]
    fn atomic_the_special_member_joining_the_inner_node_in_a_later_act_is_refused_jg1219() -> Result<(), Failure> {
        let kinds = Kinds::made()?;
        let wall = kinds.in_force()?;
        let mut held = Holding::of(&kinds)?;
        let (special, one, two, newcomer) = (held.person()?, held.person()?, held.person()?, held.person()?);
        let crew = held.node(CREW, &[one, two])?;
        let _outer = held.node(PAIR, &[special, crew])?;
        want(joined(&wall, &held, &Atom::Record, newcomer, crew), "ok", "a new person joins the inner node")?;
        want(joined(&wall, &held, &Atom::Record, special, crew), "JG1219", "the special member joins the inner node")
    }

    /// A node of the flat inner kind is judged by its own counts: a third person joins it, a fourth is refused JG1216.
    #[test]
    fn correct_a_node_of_the_flat_inner_kind_is_judged_by_its_own_counts_jg1216() -> Result<(), Failure> {
        let kinds = Kinds::made()?;
        let wall = kinds.in_force()?;
        let mut held = Holding::of(&kinds)?;
        let (special, one, two, three, four) = (held.person()?, held.person()?, held.person()?, held.person()?, held.person()?);
        let of_two = held.node(CREW, &[one, two])?;
        let full = held.node(CREW, &[one, two, three])?;
        let _outer = held.node(PAIR, &[special, of_two])?;
        want(joined(&wall, &held, &Atom::Record, three, of_two), "ok", "a third person joins a crew of two")?;
        want(joined(&wall, &held, &Atom::Record, four, full), "JG1216", "a fourth person joins a crew of three")
    }

    /// A nested kind whose inner kind the wall does not hold is refused where it is carried, JG1354; carried after its inner kind, it
    /// is held.
    #[test]
    fn enforced_a_nested_kind_whose_inner_kind_is_not_declared_is_refused_jg1354() -> Result<(), Failure> {
        let kinds = Kinds::made()?;
        let held = Holding::of(&kinds)?;
        let sealer = ed25519_dalek::SigningKey::from_bytes(&[7; 32]).verifying_key();
        let nothing = WallKinds::of(kinds.wall);
        let refused = match nothing.carry(&kinds.carried(&kinds.pair)?, id::issue(), 0, &held, &sealer) {
            Ok(_after) => "ok",
            Err(rule) => rule.code(),
        };
        want(refused,"JG1354", "the nested kind carried before its inner kind")?;
        let crew_first = nothing.carry(&kinds.carried(&kinds.crew)?, id::issue(), 0, &held, &sealer)?;
        let after = crew_first.carry(&kinds.carried(&kinds.pair)?, id::issue(), 0, &held, &sealer)?;
        same("the nested kind carried after its inner kind is held", &after.in_force(PAIR).is_some(), &true)
    }
}
