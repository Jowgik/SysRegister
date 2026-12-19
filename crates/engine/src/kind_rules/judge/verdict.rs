//! Judges one act by every rule of the judge, in their order.

use crate::cause::Cause;
use crate::kind_rules::act_plan::ActPlan;
use crate::kind_rules::judge::stepping::Stepping;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;

impl WallKinds {
    fn rule(&self, act: &ActPlan, stepping: &Stepping<'_>) -> Result<(), Rule> {
        for (_unit, pin) in act.units() {
            let _in_force = self.resolved(pin)?;
        }
        self.entry(act)?;
        self.owned(act)?;
        self.unique_values(act)?;
        self.steps(act, stepping)?;
        self.legs(act)
    }

    /// The act against the wall's kinds.
    ///
    /// # Errors
    /// The cause the act is refused with: `UnitWithoutKind`, `UnitOfNoKindInForce`, `StateStepNotAllowed`, `LegsNotBalanced`, `FactValueRepeated`, or the kind's own refusal of a step or of its nodes' counts.
    pub fn judge(&self, act: &ActPlan) -> Result<(), Cause> {
        self.rule(act, &Stepping::Held).map_err(Cause::Kind)
    }

    /// The act of a move that carries a data step, against the kinds the wall holds once it moves (`self`): as `judge` judges it, except
    /// that each state step the data step takes is one the version the wall `left` or the version it moves to names, because a step that
    /// brings a unit out of a state the new version drops is a step of the old version.
    ///
    /// # Errors
    /// As `judge`.
    pub fn judge_moving(&self, left: &Self, act: &ActPlan) -> Result<(), Cause> {
        self.rule(act, &Stepping::Between(left)).map_err(Cause::Kind)
    }
}

#[cfg(test)]
mod tests {
    use super::WallKinds;
    use crate::cause::Cause;
    use crate::command::Realized;
    use crate::kind_rules::act_plan::{ActPlan, Acting};
    use crate::kind_rules::kinds::Held;
    use crate::kind_rules::row::Declaration;
    use base::fact::FactValue;
    use base::id::{self, Uuid};
    use record::start::{Modded, Under};
    use std::collections::BTreeMap;
    use unit::access::Access;
    use unit::mods::Mod;
    use unit::records::{Entity, Sensitivity, Stateful};
    use unit::shelf::Shelf;
    use unit::transactions::{Effect, Transaction};

    fn shown<E: std::fmt::Debug>(failure: E) -> String {
        format!("{failure:?}")
    }

    fn expect(result: Result<(), Cause>, want: &str, what: &str) -> Result<(), String> {
        match result {
            Ok(()) if want == "ok" => Ok(()),
            Ok(()) => Err(format!("{what}: want {want}, got ok")),
            Err(cause) if cause.code() == want => Ok(()),
            Err(cause) => Err(format!("{what}: want {want}, got {}", cause.code())),
        }
    }

    /// The act's effects reach its transaction kind's one decision (`Transaction::decide`): an act that needs an effect its kind
    /// does not allow is refused JG1231, and one within the kind's effects passes. Before the fix, `owned` reached the
    /// transaction arm only through a unit's pin, and no unit is pinned to a transaction kind, so `decide` never ran on an act's
    /// effects, and a node begin whose parts need both a fact and a membership under a facts-only kind applied instead of being
    /// refused.
    #[test]
    fn correct_the_judge_holds_an_acts_effects_to_its_transaction_kinds_allowed_effects() -> Result<(), String> {
        let wall = id::issue();
        let body = Transaction::allowing(&[Effect::Fact], &[]).map_err(shown)?;
        let (_shelf, version) = Shelf::<Transaction>::of(wall).declared("only facts", body).map_err(shown)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, id::issue(), Held::Transaction(version))).map_err(shown)?;
        let under = Under::of("only facts", 1).map_err(shown)?;
        let judge = |effects: &[Effect]| {
            let act = ActPlan::acted(Acting::of("an act", effects), 0).stating(Vec::new(), Vec::new(), Realized::Kind(under.clone()));
            kinds.judge(&act)
        };
        expect(judge(&[Effect::Fact]), "ok", "an act whose parts are the effects the kind allows")?;
        expect(judge(&[Effect::Fact, Effect::Membership]), "JG1231", "a node begin whose parts need a membership the facts-only kind does not allow")
    }

    /// An entity kind named `name` whose state is `state` and whose fact of `attribute` is unique when `unique` says so.
    fn entity_kind(wall: Uuid, name: &str, state: Uuid, attribute: Uuid, unique: bool) -> Result<(WallKinds, Under), String> {
        let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(attribute, Sensitivity::NotSensitive).map_err(shown)?;
        let body = if unique { body.unique(attribute).map_err(shown)? } else { body };
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared(name, body).map_err(shown)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, id::issue(), Held::Entity(version))).map_err(shown)?;
        Ok((kinds, Under::of(name, 1).map_err(shown)?))
    }

    /// The facts a unit of an entity kind starts with: its state and its fact of `attribute` as `value`.
    fn starting_facts(state: Uuid, attribute: Uuid, value: &str) -> Result<BTreeMap<Uuid, FactValue>, String> {
        Ok(BTreeMap::from([(state, FactValue::text("open").map_err(shown)?), (attribute, FactValue::text(value).map_err(shown)?)]))
    }

    /// The facts of a unit whose fact of `attribute` is taken back: only its state stands.
    fn retracted_facts(state: Uuid) -> Result<BTreeMap<Uuid, FactValue>, String> {
        Ok(BTreeMap::from([(state, FactValue::text("open").map_err(shown)?)]))
    }

    /// An entity kind named `name` whose state is `state` and whose fact of `attribute` the kind does not mark unique, and a unit's
    /// own version of it whose mod does: the two declarers a unique mark is judged against (founder, 2026-11-30).
    fn modded_kind(wall: Uuid, name: &str, state: Uuid, attribute: Uuid) -> Result<(WallKinds, Under, Under), String> {
        let base = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(attribute, Sensitivity::NotSensitive).map_err(shown)?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared(name, base).map_err(shown)?;
        let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(attribute, Sensitivity::NotSensitive).map_err(shown)?.unique(attribute).map_err(shown)?;
        let made = Mod::of(&version, body).map_err(shown)?;
        let modded = Under::modded(name, version.version(), Modded::of(made.class().number(), &made.encoded()).map_err(shown)?).map_err(shown)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, id::issue(), Held::Entity(version))).map_err(shown)?;
        Ok((kinds, Under::of(name, 1).map_err(shown)?, modded))
    }

    /// A unit's mod marks a fact unique: the mark binds the unit's own version of the kind, so an unmodded peer of the kind that
    /// holds the same value is left, not refused (defects.md row 34; founder, 2026-11-30: "a kind's unique mark binds the kind; a
    /// unit's mod that marks a fact unique binds that unit alone.").
    #[test]
    fn correct_a_mods_unique_fact_leaves_the_kinds_peers() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, _plain, modded) = modded_kind(wall, "account", state, attribute)?;
        let (one, peer) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(one, modded)
            .began(one)
            .facts(one, starting_facts(state, attribute, "one")?)
            .holding("account", peer, starting_facts(state, attribute, "one")?);
        expect(kinds.judge(&act),"ok", "a modded unit and an unmodded peer holding one value")
    }

    /// Two units under one mod both mark a fact unique: the mark binds their shared version of the kind, and one value is refused.
    #[test]
    fn correct_a_mods_unique_fact_refuses_two_units_under_the_same_mod() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, _plain, modded) = modded_kind(wall, "account", state, attribute)?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, modded.clone())
            .began(first)
            .facts(first, starting_facts(state, attribute, "one")?)
            .unit(second, modded)
            .began(second)
            .facts(second, starting_facts(state, attribute, "one")?);
        expect(kinds.judge(&act),"JG1213", "two units under the same mod holding one value")
    }

    /// The control: a kind that marks nothing unique and a unit with no mod, holding one value, are judged by no unique rule.
    #[test]
    fn correct_a_kind_with_no_unique_mark_leaves_two_units_holding_one_value() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, under) = entity_kind(wall, "account", state, attribute, false)?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, under.clone())
            .began(first)
            .facts(first, starting_facts(state, attribute, "one")?)
            .unit(second, under)
            .began(second)
            .facts(second, starting_facts(state, attribute, "one")?);
        expect(kinds.judge(&act),"ok", "two units of a kind with no unique mark holding one value")
    }

    /// Two units of one kind: the second starts holding what the first holds, and the kind declares that fact unique.
    #[test]
    fn correct_a_unique_fact_two_units_of_the_kind_with_one_value_are_refused_jg1213() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, under) = entity_kind(wall, "account", state, attribute, true)?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, under.clone())
            .began(first)
            .facts(first, starting_facts(state, attribute, "one")?)
            .unit(second, under)
            .began(second)
            .facts(second, starting_facts(state, attribute, "one")?);
        expect(kinds.judge(&act),"JG1213", "two units of the kind holding one value")
    }

    /// Two units of one kind holding two values of the unique fact pass.
    #[test]
    fn correct_a_unique_fact_two_units_of_the_kind_with_two_values_pass() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, under) = entity_kind(wall, "account", state, attribute, true)?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, under.clone())
            .began(first)
            .facts(first, starting_facts(state, attribute, "one")?)
            .unit(second, under)
            .began(second)
            .facts(second, starting_facts(state, attribute, "two")?);
        expect(kinds.judge(&act),"ok", "two units of the kind holding two values")
    }

    /// Two kinds of the wall describe the same attribute and declare it unique: one value of each is no collision, because
    /// the rule is the kind's.
    #[test]
    fn correct_a_unique_fact_two_kinds_with_the_same_attribute_do_not_collide() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (first_kinds, first_under) = entity_kind(wall, "account", state, attribute, true)?;
        let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(attribute, Sensitivity::NotSensitive).map_err(shown)?.unique(attribute).map_err(shown)?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared("other", body).map_err(shown)?;
        let kinds = first_kinds.declared(&Declaration::of(wall, id::issue(), Held::Entity(version))).map_err(shown)?;
        let other_under = Under::of("other", 1).map_err(shown)?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, first_under)
            .began(first)
            .facts(first, starting_facts(state, attribute, "one")?)
            .unit(second, other_under)
            .began(second)
            .facts(second, starting_facts(state, attribute, "one")?);
        expect(kinds.judge(&act),"ok", "two kinds holding one value of one attribute")
    }

    /// The unit that held the value takes it back in the act that another unit takes it: the value is free, and the act
    /// passes. With the holder left untouched, the same act is refused.
    #[test]
    fn correct_a_unique_fact_a_retracted_value_is_free_again() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, under) = entity_kind(wall, "account", state, attribute, true)?;
        let (holder, taker) = (id::issue(), id::issue());
        let freed = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(holder, under.clone())
            .facts(holder, retracted_facts(state)?)
            .unit(taker, under.clone())
            .began(taker)
            .facts(taker, starting_facts(state, attribute, "one")?);
        let held = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .holding("account", holder, starting_facts(state, attribute, "one")?)
            .unit(taker, under)
            .began(taker)
            .facts(taker, starting_facts(state, attribute, "one")?);
        expect(kinds.judge(&freed), "ok", "the holder takes the value back in the act that takes it")?;
        expect(kinds.judge(&held), "JG1213", "the holder keeps the value while another unit takes it")
    }

    /// An entity kind named `name` whose state is `state` and whose fact of `attribute` is unique, compared by `comparison`.
    fn compared_kind(wall: Uuid, name: &str, state: Uuid, attribute: Uuid, comparison: unit::unique::Comparison) -> Result<(WallKinds, Under), String> {
        let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(attribute, Sensitivity::NotSensitive).map_err(shown)?.unique_by(attribute, comparison).map_err(shown)?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared(name, body).map_err(shown)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, id::issue(), Held::Entity(version))).map_err(shown)?;
        Ok((kinds, Under::of(name, 1).map_err(shown)?))
    }

    /// An exact comparison holds `A-1` and `a-1` apart: the two units of the kind are no collision.
    #[test]
    fn correct_a_unique_text_fact_exact_accepts_a_case_variant() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, under) = compared_kind(wall, "account", state, attribute, unit::unique::Comparison::exact())?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, under.clone())
            .began(first)
            .facts(first, starting_facts(state, attribute, "A-1")?)
            .unit(second, under)
            .began(second)
            .facts(second, starting_facts(state, attribute, "a-1")?);
        expect(kinds.judge(&act), "ok", "two units holding a case variant under exact")
    }

    /// An ignoring-case comparison holds `A-1` and `a-1` equal: the second unit of the kind is refused JG1213.
    #[test]
    fn correct_a_unique_text_fact_ignoring_case_refuses_a_case_variant_jg1213() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let (kinds, under) = compared_kind(wall, "account", state, attribute, unit::unique::Comparison::ignoring_case())?;
        let (first, second) = (id::issue(), id::issue());
        let act = ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
            .unit(first, under.clone())
            .began(first)
            .facts(first, starting_facts(state, attribute, "A-1")?)
            .unit(second, under)
            .began(second)
            .facts(second, starting_facts(state, attribute, "a-1")?);
        expect(kinds.judge(&act), "JG1213", "two units holding a case variant under ignoring case")
    }

    /// Each version compares by the folding table it pins: `À` and `à` are apart under the ASCII table and one under the Latin-1.
    #[test]
    fn correct_a_unique_text_fact_compares_by_its_versions_own_table() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let unit_start = |under: Under| -> Result<ActPlan, String> {
            let (first, second) = (id::issue(), id::issue());
            Ok(ActPlan::acted(Acting::of("an act", &[Effect::Fact]), 0)
                .unit(first, under.clone())
                .began(first)
                .facts(first, starting_facts(state, attribute, "À")?)
                .unit(second, under)
                .began(second)
                .facts(second, starting_facts(state, attribute, "à")?))
        };
        let (ascii, ascii_under) = compared_kind(wall, "ascii_account", state, attribute, unit::unique::Comparison::IgnoringCase(unit::unique::FoldTable::Ascii))?;
        let (latin1, latin1_under) = compared_kind(wall, "latin_account", state, attribute, unit::unique::Comparison::IgnoringCase(unit::unique::FoldTable::Latin1))?;
        expect(ascii.judge(&unit_start(ascii_under)?), "ok", "the ASCII table keeps the accented letters apart")?;
        expect(latin1.judge(&unit_start(latin1_under)?), "JG1213", "the Latin-1 table holds the accented letters equal")
    }
}
