//! Enforcement and correctness of the rules a kind declares (promises 5 and 6; design.md 4.3: "the writer checks every rule a changed
//! unit meets, whichever level the call entered by"). A developer declares a rule on a kind with each operator of the closed set and
//! then asks for a unit at each edge of it, one inside and one outside, by every door that can set the fact: a start, a restatement
//! and a retraction. A rule over a holding is asked by the one door that does not state a fact, a path. Each refusal carries the
//! operator's own code, so a refusal cannot pass for the wrong reason.

use crate::rig::{Attrs, Kept, Rig, Wall, pair, run, shown};
use base::fact::{FactType, FactValue};
use engine::command::{Changing, FactAsk, Starting};
use operators::rule::{Holder, Operand, Operator, Rule};
use operators::value::Value;
use record::fact::Stance;
use record::value::{Permit, Sides};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};

/// One operator, the number or the two numbers it is declared with, the counts it holds for and the counts it refuses, and the code
/// of its own refusal.
struct Edge {
    name: &'static str,
    operator: Operator,
    bounds: (i64, i64),
    inside: &'static [i64],
    outside: &'static [i64],
    code: &'static str,
}

/// The seven operators over a number, each at its edge.
const EDGES: [Edge; 7] = [
    Edge { name: "equal", operator: Operator::Equal, bounds: (5, 5), inside: &[5], outside: &[4, 6], code: "JG1300" },
    Edge { name: "differ", operator: Operator::NotEqual, bounds: (5, 5), inside: &[4, 6, 0], outside: &[5], code: "JG1301" },
    Edge { name: "less", operator: Operator::LessThan, bounds: (5, 5), inside: &[4, 0], outside: &[5, 6], code: "JG1302" },
    Edge { name: "less_or_equal", operator: Operator::LessThanOrEqual, bounds: (5, 5), inside: &[5, 4], outside: &[6, 1000], code: "JG1303" },
    Edge { name: "greater", operator: Operator::GreaterThan, bounds: (5, 5), inside: &[6, 1000], outside: &[5, 4, 0], code: "JG1304" },
    Edge { name: "greater_or_equal", operator: Operator::GreaterThanOrEqual, bounds: (5, 5), inside: &[5, 6], outside: &[4, 0], code: "JG1305" },
    Edge { name: "between", operator: Operator::Between, bounds: (3, 7), inside: &[3, 5, 7], outside: &[2, 8], code: "JG1306" },
];

/// The kind of units whose count meets the rule of `edge`.
fn ruled(attrs: &Attrs, edge: &Edge) -> Result<Entity, String> {
    let count = Operand::Fact { holder: Holder::Unit, attribute: attrs.count, fact_type: FactType::Number };
    let number = |at: i64| Value::fact(FactValue::number(at));
    let right = if edge.operator == Operator::Between { Operand::Bounds { low: number(edge.bounds.0), high: number(edge.bounds.1) } } else { Operand::Constant(number(edge.bounds.0)) };
    let rule = Rule::declared(count, edge.operator.clone(), right).map_err(shown)?;
    Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.with(attrs.count, Sensitivity::NotSensitive)).and_then(|body| body.ruled(rule)).map_err(shown)
}

/// A unit of the kind `kept` in its first state stating the number `count`, or none.
fn counting(kept: &Kept<Entity>, attrs: &Attrs, count: Option<i64>) -> Result<Starting, String> {
    let start = Starting::of_version(&kept.version).map_err(shown)?.stating(attrs.stated("active")?);
    Ok(match count {
        Some(at) => start.stating(FactAsk::new(attrs.count, FactValue::number(at), Stance::Assert)),
        None => start,
    })
}

#[test]
fn enforced_each_operator_of_the_closed_set_holds_a_declared_rule_at_its_edge_by_a_start_a_restatement_and_a_retraction() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        for edge in &EDGES {
            let kept = Rig::first_of(rig.declares(&format!("edge_{}", edge.name), vec![ruled(&attrs, edge)?]).await?)?;
            wall.does(wall.moves_to(&kept)?, "the wall moves to the ruled kind").await?;
            let mut standing = Vec::new();
            for at in edge.inside {
                let unit = counting(&kept, &attrs, Some(*at))?;
                wall.does(wall.command("starts a unit inside the rule")?.starting(unit.clone()), &format!("{}: a count of {at} is inside", edge.name)).await?;
                standing.push(unit);
            }
            for at in edge.outside {
                let unit = counting(&kept, &attrs, Some(*at))?;
                wall.refuses(wall.command("starts a unit outside the rule")?.starting(unit), edge.code, &format!("WON: {}: a unit started at {at}, outside the rule", edge.name)).await?;
            }
            wall.refuses(wall.command("starts a unit stating no count")?.starting(counting(&kept, &attrs, None)?), "JG1325", &format!("WON: {}: a unit started without the fact its rule reads", edge.name)).await?;
            let Some(held) = standing.first() else {
                return Err(format!("{}: no unit inside the rule", edge.name));
            };
            for at in edge.outside {
                let change = Changing::new(held.unit()).stating(FactAsk::new(attrs.count, FactValue::number(*at), Stance::Assert));
                wall.refuses(wall.command("restates the count outside the rule")?.changing(change), edge.code, &format!("WON: {}: a unit restated at {at}, outside the rule", edge.name)).await?;
            }
            let Some(first_inside) = edge.inside.first() else {
                return Err(format!("{}: no count inside the rule", edge.name));
            };
            let retract = Changing::new(held.unit()).stating(FactAsk::new(attrs.count, FactValue::number(*first_inside), Stance::Retract));
            wall.refuses(wall.command("takes the count back")?.changing(retract), "JG1325", &format!("WON: {}: a unit that took back the fact its rule reads", edge.name)).await?;
        }
        rig.audit(wall).await
    })
}

/// The kind of units that may not owe and hold value in the measure, and, when `capped`, whose holding is at most 100.
fn cup(attrs: &Attrs, capped: bool) -> Result<Entity, String> {
    let plain = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open)
        .map(|body| body.valued(Sides::declare(Permit::Refused, Permit::Allowed)))
        .and_then(|body| body.measuring(attrs.measure))
        .map_err(shown)?;
    if !capped {
        return Ok(plain);
    }
    let holding = Operand::Holding { holder: Holder::Unit, measure: attrs.measure };
    let cap = Operand::Constant(Value::fact(FactValue::amount(100).map_err(shown)?));
    let rule = Rule::declared(holding, Operator::LessThanOrEqual, cap).map_err(shown)?;
    plain.ruled(rule).map_err(shown)
}

/// A fund, which may owe: where the value for the capped units comes from.
async fn funded(rig: &Rig, wall: &Wall) -> Result<Starting, String> {
    let fund = rig.fund()?;
    wall.does(wall.command("starts a fund")?.starting(fund.clone()), "a fund").await?;
    Ok(fund)
}

#[test]
fn enforced_a_rule_over_a_holding_is_held_when_value_arrives_by_a_path_and_no_fact_is_stated() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let (open, capped) = pair(rig.declares("cup", vec![cup(&attrs, false)?, cup(&attrs, true)?]).await?)?;
        wall.does(wall.moves_to(&open)?, "the wall moves to the cup kind that has no cap").await?;
        let fund = funded(&rig, wall).await?;
        let one = Starting::of_version(&open.version).map_err(shown)?.stating(attrs.stated("active")?);
        wall.does(wall.command("starts a cup")?.starting(one.clone()), "a cup").await?;
        let into = |minor: i64| rig.legs((fund.unit(), &rig.kinds.fund), (one.unit(), &capped), minor);
        wall.does(wall.moving("the fund gives the cup 100", vec![into(100)?])?, "100 in the cup, which has no cap yet").await?;
        wall.does(wall.moves_to(&capped)?, "the wall moves to the cup kind with a cap of 100, the cup holding exactly 100").await?;
        wall.refuses(wall.moving("one more into the full cup", vec![into(1)?])?, "JG1303", "WON: a path took a unit with a cap of 100 to 101, no fact stated").await?;
        wall.refuses(wall.moving("two legs of 60 into the cup in one act", vec![into(60)?, into(60)?])?, "JG1303", "WON: two legs into one unit in one act took it past the cap").await?;
        let out = rig.legs((one.unit(), &capped), (fund.unit(), &rig.kinds.fund), 50)?;
        wall.refuses(wall.moving("takes 50 out and puts 60 in: the net leaves the cup at 110", vec![out.clone(), into(60)?])?, "JG1303", "WON: an act whose net left a unit at 110 against a cap of 100 was applied").await?;
        wall.does(wall.moving("takes 50 out and puts 40 in: the net leaves the cup at 90", vec![out, into(40)?])?, "a net that leaves the cup under the cap, whose legs alone pass it").await?;
        rig.audit(wall).await
    })
}

// Defects row 47: a unit cannot take back the state fact its kind requires of every unit.

#[test]
fn correct_a_unit_cannot_take_back_the_state_its_kind_requires_and_goes_on_by_the_steps_the_kind_names() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let stock = rig.stock("stateful", 1)?;
        wall.does(wall.command("starts a stock")?.starting(stock.clone()), "a stock").await?;
        let take_back = Changing::new(stock.unit()).stating(FactAsk::new(attrs.state, FactValue::text("draft").map_err(shown)?, Stance::Retract));
        let attack = wall.writer.apply(wall.command("takes the state back")?.changing(take_back)).await;
        let code = crate::rig::refusal_code(&attack, "WON: a unit took back its state: the kind requires one")?;
        println!("the state taken back: {code}");
        let now = rig.state_of(wall, stock.unit()).await?;
        if now != "draft" {
            return Err(format!("the refused act left the unit in {now:?}, want draft"));
        }
        wall.does(rig.steps(wall, stock.unit(), "open")?, "the good case: the unit takes the step its kind names").await?;
        rig.audit(wall).await
    })
}

// Defects row 48: a kind whose rule reads a holding can start a unit, which holds zero in each measure its kind declares.

#[test]
fn correct_a_unit_can_be_started_under_a_kind_whose_rule_reads_a_holding() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let capped = Rig::first_of(rig.declares("capped", vec![cup(&attrs, true)?]).await?)?;
        wall.does(wall.moves_to(&capped)?, "the wall moves to the cup kind with a cap of 100").await?;
        let one = Starting::of_version(&capped.version).map_err(shown)?.stating(attrs.stated("active")?);
        let attack = wall.writer.apply(wall.command("starts a cup under the kind with a cap")?.starting(one)).await;
        let _started = crate::rig::applied(attack, "WON: a kind that declares a rule over a holding can start no unit: a start holds no value, a path to a unit not started is refused, and one act is one operation")?;
        Ok(())
    })
}
