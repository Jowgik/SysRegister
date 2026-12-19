//! The move judged on sides, measures, described facts and rules, not on state alone (defects row 43; design.md 4.7: "a move, or
//! a new version, is refused while any unit or node breaks it"). Four attacks, each beside its good case on the control wall.

use crate::rig::{Attrs, Kept, Rig, Wall, pair, refused, run, shown};
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use engine::command::{FactAsk, Starting};
use engine::kind_rules::judge::Declared as Leg;
use operators::rule::{Holder, Operand, Operator, Rule};
use operators::value::Value;
use record::fact::Stance;
use record::value::{Permit, Sides};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};

/// A kind of units that hold value in each of `measures` and may owe or not as `owe` says.
fn ledger(attrs: &Attrs, owe: Permit, measures: &[Uuid]) -> Result<Entity, String> {
    let mut body = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.valued(Sides::declare(owe, Permit::Allowed));
    for measure in measures {
        body = body.measuring(*measure).map_err(shown)?;
    }
    Ok(body)
}

/// A unit of `kept` in `state`, not yet started.
fn unit_of(kept: &Kept<Entity>, attrs: &Attrs, state: &str) -> Result<Starting, String> {
    Ok(Starting::of_version(&kept.version).map_err(shown)?.stating(attrs.stated(state)?))
}

// Defects row 43: a move to a kind version is judged on every unit's states, sides, measures, described facts and declared rules
// (design.md 4.7: "a move, or a new version, is refused while any unit or node breaks it").

/// A unit of `kept` in its first state, stating the number `count`.
fn counted(kept: &Kept<Entity>, attrs: &Attrs, count: i64) -> Result<Starting, String> {
    Ok(unit_of(kept, attrs, "active")?.stating(FactAsk::new(attrs.count, FactValue::number(count), Stance::Assert)))
}

/// The good case of a move: a wall with nothing of the kind in the way moves to version 1 and then to version 2.
async fn moves_clear(rig: &Rig, first: &Kept<Entity>, second: &Kept<Entity>, what: &str) -> Result<(), String> {
    let wall = &rig.b;
    wall.does(wall.moves_to(first)?, what).await?;
    wall.does(wall.moves_to(second)?, what).await
}

/// `wall` moves to `first`, starts two units of it and moves `minor` of the measure from the first to the second: the first owes it.
async fn in_debt(wall: &Wall, attrs: &Attrs, first: &Kept<Entity>, measure: Uuid, minor: i64) -> Result<Starting, String> {
    wall.does(wall.moves_to(first)?, "the wall moves to version 1").await?;
    let (debtor, lender) = (unit_of(first, attrs, "active")?, unit_of(first, attrs, "active")?);
    wall.does(wall.command("starts a debtor and a lender")?.starting(debtor.clone()).starting(lender.clone()), "two units started").await?;
    let owing = Leg::between(measure, debtor.unit(), &first.version, lender.unit(), &first.version).map_err(shown)?.moving(minor).map_err(shown)?;
    wall.does(wall.moving("the debtor gives the lender value", vec![owing])?, "a path between the two units").await?;
    Ok(debtor)
}

#[test]
fn compatible_a_move_to_a_version_that_forbids_owing_is_refused_while_a_unit_owes() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let bodies = vec![ledger(&attrs, Permit::Allowed, &[attrs.measure])?, ledger(&attrs, Permit::Refused, &[attrs.measure])?];
        let (first, second) = pair(rig.declares("ledger", bodies).await?)?;
        moves_clear(&rig, &first, &second, "the control wall moves to the version that forbids owing, with no debt").await?;
        let _debtor = in_debt(wall, &attrs, &first, attrs.measure, 50).await?;
        let attack = wall.writer.apply(wall.moves_to(&second)?).await;
        refused(attack, "JG1259", "WON: the wall moved to the version of the kind that forbids owing while a unit of it holds -50")?;
        rig.audit(wall).await
    })
}

#[test]
fn compatible_a_move_to_a_version_that_drops_a_measure_is_refused_while_a_unit_holds_value_in_it() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let bodies = vec![ledger(&attrs, Permit::Allowed, &[attrs.measure, attrs.other_measure])?, ledger(&attrs, Permit::Allowed, &[attrs.other_measure])?];
        let (first, second) = pair(rig.declares("ledger", bodies).await?)?;
        moves_clear(&rig, &first, &second, "the control wall moves to the version that drops the measure, holding nothing").await?;
        let _debtor = in_debt(wall, &attrs, &first, attrs.measure, 50).await?;
        let attack = wall.writer.apply(wall.moves_to(&second)?).await;
        refused(attack, "JG1259", "WON: the wall moved to the version of the kind that no longer declares the measure a unit holds value in")?;
        rig.audit(wall).await
    })
}

#[test]
fn compatible_a_move_to_a_version_that_adds_a_rule_is_refused_while_a_unit_breaks_it() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let plain = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.with(attrs.count, Sensitivity::NotSensitive)).map_err(shown)?;
        let at_least_five = Rule::declared(
            Operand::Fact { holder: Holder::Unit, attribute: attrs.count, fact_type: FactType::Number },
            Operator::GreaterThanOrEqual,
            Operand::Constant(Value::fact(FactValue::number(5))),
        )
        .map_err(shown)?;
        let ruled = plain.clone().ruled(at_least_five).map_err(shown)?;
        let (first, second) = pair(rig.declares("counted", vec![plain, ruled]).await?)?;
        let control = &rig.b;
        control.does(control.moves_to(&first)?, "the control wall moves to version 1").await?;
        control.does(control.command("starts a unit that meets the rule")?.starting(counted(&first, &attrs, 7)?), "a unit with a count of 7").await?;
        control.does(control.moves_to(&second)?, "the control wall moves to the version with the rule, every unit meeting it").await?;
        wall.does(wall.moves_to(&first)?, "the wall moves to version 1").await?;
        wall.does(wall.command("starts a unit that will break the rule")?.starting(counted(&first, &attrs, 1)?), "a unit with a count of 1").await?;
        let attack = wall.writer.apply(wall.moves_to(&second)?).await;
        refused(attack, "JG1259", "WON: the wall moved to the version that holds every unit to a count of 5 while its unit counts 1")?;
        rig.audit(wall).await
    })
}

#[test]
fn compatible_a_move_to_a_version_that_no_longer_describes_a_fact_is_refused_while_a_unit_states_it() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let wide = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.with(attrs.count, Sensitivity::NotSensitive)).map_err(shown)?;
        let narrow = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
        let (first, second) = pair(rig.declares("described", vec![wide, narrow]).await?)?;
        let control = &rig.b;
        control.does(control.moves_to(&first)?, "the control wall moves to version 1").await?;
        control.does(control.command("starts a unit that states no count")?.starting(unit_of(&first, &attrs, "active")?), "a unit stating no count").await?;
        control.does(control.moves_to(&second)?, "the control wall moves to the version that describes no count, no unit stating one").await?;
        wall.does(wall.moves_to(&first)?, "the wall moves to version 1").await?;
        wall.does(wall.command("starts a unit that states a count")?.starting(counted(&first, &attrs, 3)?), "a unit with a count of 3").await?;
        let attack = wall.writer.apply(wall.moves_to(&second)?).await;
        refused(attack, "JG1259", "WON: the wall moved to the version that describes no count while its unit states a count of 3")?;
        rig.audit(wall).await
    })
}
