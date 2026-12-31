//! A kind's rule over a decimal fact, judged by the writer (docs/research/decimal-facts.md, "Left out" item 1): the rate kind of
//! `unit.rs` with two rules, the rate above 0 and the rate at most its ceiling, a decimal of another scale. Each rule is judged by
//! the operators' order of a decimal, exact at any two scales, and a start or a change that breaks one is refused with the operator's
//! own code. Each check is named by its bar. No assert macro (clippy.toml): each returns `Result<(), Failure>`.

use unit::records::Stateful;
use crate::common::{DecimalWorld, Failure, Founded, World, applied, lane_of, ok, denied, rows, run, sealer_of};
use base::fact::{FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::writer::Clock;
use engine::kind_rules::refusal::Rule;
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Operand, Operator, Rule as Guard};
use operators::value::Value;
use base::id as attribute;
use record::fact::{FactRow, Stance};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Shelf, Version};
use fixture::shared::fact_of;

const KIND: &str = "ceiled";

#[derive(Debug, Clone)]
struct Names {
    state: Uuid,
    rate: Uuid,
    ceiling: Uuid,
}

/// The kind: the rate (scale 8) is above 0 and at most the ceiling (scale 4).
fn kind(names: &Names) -> Result<Entity, Failure> {
    let positive = Guard::declared(fact_of(names.rate), Operator::GreaterThan, Operand::Constant(FactValue::decimal(0, 0).map(Value::fact)?))?;
    let within = Guard::declared(fact_of(names.rate), Operator::LessThanOrEqual, fact_of(names.ceiling))?;
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(names.rate, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.ceiling, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(positive))
        .and_then(|entity| entity.ruled(within))?)
}

fn asked(attribute: Uuid, units: i64, scale: i64) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::decimal(units, scale)?, Stance::Assert))
}

/// A start with the rate `rate` at scale 8 and the ceiling `ceiling` at scale 4.
fn start(names: &Names, rate: i64, ceiling: i64) -> Result<Starting, Failure> {
    let open = FactAsk::new(names.state, FactValue::text("open")?, Stance::Assert);
    Ok(Starting::of_version(&version(names)?)?.stating(open).stating(asked(names.rate, rate, 8)?).stating(asked(names.ceiling, ceiling, 4)?))
}

/// Version 1 of the kind: what the project declares and every start names (a version holds no wall, so this one equals the project's).
fn version(names: &Names) -> Result<Version<Entity>, Failure> {
    Ok(Shelf::<Entity>::of(Uuid::nil()).declared(KIND, kind(names)?)?.1)
}

/// The declarations of the three attributes the kind names, as the project and the wall each declare them.
fn declarations(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
    [(names.state, StatedLimits::text(0, 1_048_576, engine::declaration::format::every())), (names.rate, StatedLimits::decimal(8, -100_000_000_000_000, 100_000_000_000_000)), (names.ceiling, StatedLimits::decimal(4, 0, 10_000_000_000))]
        .iter()
        .map(|(attribute, limits)| -> Result<FactDeclaration, Failure> { Ok(FactDeclaration::parse(&attribute.to_string(), limits)?) })
        .collect()
}

fn operator_cause(refusal: OperatorRefusal) -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::Operator(refusal)))
}

/// A project declaring the kind, and one wall carrying it with its three attributes declared.
async fn wall() -> Result<(crate::common::Lane, Names, Founded), Failure> {
    let lane = lane_of(16).await?;
    let names = Names { state: attribute::issue(), rate: attribute::issue(), ceiling: attribute::issue() };
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let version = version(&names)?;
    let covers = declarations(&names)?;
    let mut project_declares = DeclaringCommand::new(project.received()?, String::from("declares the facts the kind names"))?;
    for declaration in &covers {
        project_declares = project_declares.declaring(Declare::Fact(declaration.clone()));
    }
    ok(pwriter.apply(project_declares).await, "the project declares the facts the kind names")?;
    let carry = |world: &World, carried: &Carried| -> Result<Command, Failure> {
        let mut sent = command(world, "carries a kind version")?;
        for fact in carried.facts()? {
            sent = sent.action_stating(fact);
        }
        Ok(sent)
    };
    let declared = applied(pwriter.apply(carry(&project, &defines.defines(&version, &covers)?)?).await, "the project declares the kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, declared, &sealer_of(pwriter.wall())).await?;
    let kept = crate::unit::kept_under(&lane, &defines, World::new()).await?;
    let declare = |attribute: Uuid, limits: &StatedLimits| FactDeclaration::parse(&attribute.to_string(), limits).map(Declare::Fact);
    let declaring = DeclaringCommand::new(kept.world.received()?, String::from("declares the facts"))?
        .declaring(declare(names.state, &StatedLimits::text(0, 1_048_576, engine::declaration::format::every()))?)
        .declaring(declare(names.rate, &StatedLimits::decimal(8, -100_000_000_000_000, 100_000_000_000_000))?)
        .declaring(declare(names.ceiling, &StatedLimits::decimal(4, 0, 10_000_000_000))?);
    ok(kept.writer.apply(declaring).await, "the wall declares the facts")?;
    ok(kept.writer.apply(carry(&kept.world, &defines.moved(&version, sealed, &covers)?)?).await, "the wall carries the kind")?;
    Ok((lane, names, kept))
}

#[test]
fn correct_a_kinds_rule_over_decimal_facts_at_two_scales_is_judged_exact_by_the_writer_and_refused_with_the_operators_code() -> Result<(), Failure> {
    run(async {
        let (lane, names, kept) = wall().await?;
        let send = |starting: &Starting| -> Result<Command, Failure> { Ok(command(&kept.world, "starts")?.starting(starting.clone())) };
        let at_ceiling = start(&names, 150_000_000_000, 15_000_000)?;
        ok(kept.writer.apply(send(&at_ceiling)?).await, "1500.00000000 at a ceiling of 1500.0000")?;
        denied(kept.writer.apply(send(&start(&names, 150_000_000_001, 15_000_000)?)?).await, &operator_cause(OperatorRefusal::MustBeLessOrEqual), "1500.00000001 above a ceiling of 1500.0000")?;
        denied(kept.writer.apply(send(&start(&names, 0, 15_000_000)?)?).await, &operator_cause(OperatorRefusal::MustBeGreater), "a rate of 0")?;
        denied(kept.writer.apply(send(&start(&names, -1, 15_000_000)?)?).await, &operator_cause(OperatorRefusal::MustBeGreater), "a rate of -0.00000001")?;
        let lowest = start(&names, 1, 15_000_000)?;
        ok(kept.writer.apply(send(&lowest)?).await, "a rate of 0.00000001")?;
        let raise = Changing::new(lowest.unit()).stating(asked(names.rate, 150_000_000_001, 8)?);
        denied(kept.writer.apply(command(&kept.world, "changes")?.changing(raise)).await, &operator_cause(OperatorRefusal::MustBeLessOrEqual), "a change above the ceiling")?;
        let both = Changing::new(lowest.unit()).stating(asked(names.rate, 150_000_000_001, 8)?).stating(asked(names.ceiling, 15_000_001, 4)?);
        ok(kept.writer.apply(command(&kept.world, "changes")?.changing(both)).await, "the rate and the ceiling raised together")?;
        let facts: Vec<FactRow<Read>> = rows(&lane.walls, &kept.writer, store::record::fact::FactColumn::Table).await?;
        let rates = facts.iter().filter(|row| row.unit() == lowest.unit() && row.attribute() == names.rate).count();
        support::say!("correct: decimal rule: 1500.00000000 <= 1500.0000 held, 1500.00000001 refused JG1303, 0 and -0.00000001 refused JG1304; the unit holds {rates} rate rows");
        if rates == 2 { Ok(()) } else { Err(Failure::unequal("the unit's rate rows", &2_i32, &rates)) }
    })
}

pub(crate) fn command(world: &World, reason: &str) -> Result<Command, Failure> {
    Ok(Command::new(world.received()?, String::from(reason), Vec::new())?)
}
