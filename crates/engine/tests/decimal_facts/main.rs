//! The decimal fact in the engine (docs/research/decimal-facts.md): a declaration states the scale and the range in whole units,
//! a value of another scale or outside the range is refused with its exact code beside the value that passes, and a decimal
//! declaration is made through the engine's one door, once, whole or not at all, per wall, under twenty competing callers. Each
//! check is named by its bar. No assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names.

mod common;
mod order;
mod proof;
mod rule;
mod unit;

use action::operation::Operation;
use base::fact::FactValue;
use base::id;
use common::{DecimalWorld, Failure, World, denied, found, lane, ok, run};
use engine::cause::Cause;
use engine::command::{Declare, DeclaringCommand};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use std::time::Instant;
use tokio::sync::Barrier;
use support::row::want;

fn rate(scale: i64) -> Result<FactDeclaration, Failure> {
    Ok(FactDeclaration::parse(&id::issue().to_string(), &StatedLimits::decimal(scale, 0, 1_000_000))?)
}

#[test]
fn correct_a_decimal_is_held_to_its_scale_and_its_range_and_each_refusal_has_its_code() -> Result<(), Failure> {
    let tax = rate(4)?;
    let good = FactValue::decimal(825, 4)?;
    let checked = tax.check(&good)?;
    if checked.value() != &good {
        return Err(Failure::unequal("0.0825 as it is checked", &good, &checked));
    }
    want("0.82 at scale 2 where scale 4 is declared", tax.check(&FactValue::decimal(82, 2)?), &FactRefusal::FactScaleWrong)?;
    want("above the most", tax.check(&FactValue::decimal(1_000_001, 4)?), &FactRefusal::FactAboveRange)?;
    want("below the least", tax.check(&FactValue::decimal(-1, 4)?), &FactRefusal::FactBelowRange)?;
    for edge in [0, 1_000_000] {
        let held = FactValue::decimal(edge, 4)?;
        let checked = tax.check(&held)?;
        if checked.value() != &held {
            return Err(Failure::unequal("an edge of the range as it is checked", &held, &checked));
        }
    }
    want("a number where a decimal is declared", tax.check(&FactValue::number(5)), &FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch))?;
    let count = FactDeclaration::parse(&id::issue().to_string(), &StatedLimits::number(0, 9))?;
    want("a decimal where a number is declared", count.check(&good), &FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch))?;
    let stated = |limits: &StatedLimits| FactDeclaration::parse(&id::issue().to_string(), limits);
    want("a decimal declared with no scale", StatedLimits::spanned(&base::fact::FactType::Decimal, 0, 10), &FactRefusal::LimitsMissing)?;
    want("scale 19", stated(&StatedLimits::decimal(19, 0, 10)), &FactRefusal::LimitOutOfType)?;
    want("scale -1", stated(&StatedLimits::decimal(-1, 0, 10)), &FactRefusal::LimitOutOfType)?;
    want("the lowest i64 as a limit", stated(&StatedLimits::decimal(2, i64::MIN, 10)), &FactRefusal::LimitOutOfType)?;
    want("limits reversed", stated(&StatedLimits::decimal(2, 10, 1)), &FactRefusal::LimitsReversed)?;
    Ok(())
}

#[test]
fn correct_a_decimal_declaration_is_applied_by_the_engine_and_stands_for_its_wall() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &[Operation::Declare]).await?;
        let declaration = rate(8)?;
        let attribute = declaration.attribute();
        let command = || -> Result<DeclaringCommand, Failure> {
            Ok(DeclaringCommand::new(wall.world.received()?, String::from("declares a rate"))?)
        };
        ok(wall.writer.apply(command()?.declaring(Declare::Fact(declaration.clone()))).await, "the decimal declaration")?;
        denied(
            wall.writer.apply(command()?.declaring(Declare::Fact(declaration))).await,
            &Cause::Declaration(DeclarationRefusal::AttributeAlreadyDeclared),
            &format!("the same attribute {attribute} again"),
        )
    })
}

#[test]
fn atomic_a_command_that_declares_an_attribute_twice_is_refused_whole_and_keeps_neither() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &[Operation::Declare]).await?;
        let declaration = rate(4)?;
        let command = || -> Result<DeclaringCommand, Failure> { Ok(DeclaringCommand::new(wall.world.received()?, String::from("declares a rate"))?) };
        let twice = command()?.declaring(Declare::Fact(declaration.clone())).declaring(Declare::Fact(declaration.clone()));
        denied(wall.writer.apply(twice).await, &Cause::Declaration(DeclarationRefusal::AttributeAlreadyDeclared), "the attribute twice in one command")?;
        ok(wall.writer.apply(command()?.declaring(Declare::Fact(declaration))).await, "the declaration alone, after the refused command kept nothing")
    })
}

#[test]
fn isolated_two_walls_declare_the_same_decimal_attribute_each_once() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let first = found(&lane, World::new(), &[Operation::Declare]).await?;
        let second = found(&lane, World::new(), &[Operation::Declare]).await?;
        let declaration = rate(6)?;
        for wall in [&first, &second] {
            let command = DeclaringCommand::new(wall.world.received()?, String::from("declares a rate"))?;
            ok(wall.writer.apply(command.declaring(Declare::Fact(declaration.clone()))).await, "a wall's own declaration of the shared attribute")?;
        }
        Ok(())
    })
}

#[test]
fn concurrent_twenty_callers_declare_one_decimal_attribute_and_exactly_one_wins_in_each_of_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        for round in 0_i32..20_i32 {
            let wall = found(&lane, World::new(), &[Operation::Declare]).await?;
            let declaration = rate(4)?;
            let gate = std::sync::Arc::new(Barrier::new(20));
            let mut tasks = Vec::new();
            for _caller in 0_i32..20_i32 {
                let (writer, gate, declaration) = (wall.writer.clone(), gate.clone(), declaration.clone());
                let command = DeclaringCommand::new(wall.world.received()?, String::from("declares a rate"))?.declaring(Declare::Fact(declaration));
                tasks.push(tokio::spawn(async move {
                    let _held = gate.wait().await;
                    writer.apply(command).await
                }));
            }
            let (mut applied, mut refusals) = (0_u32, 0_u32);
            for task in tasks {
                match task.await? {
                    Ok(engine::outcome::Outcome::Applied(_)) => applied += 1,
                    Ok(engine::outcome::Outcome::Refused(_) | engine::outcome::Outcome::Repeated(_)) => refusals += 1,
                    other => return Err(Failure::unequal("the outcome of a caller", "applied or refused", &other).within(&("round", round))),
                }
            }
            if applied != 1 || refusals != 19 {
                return Err(Failure::unequal("the acts applied and refused of 20", &(1, 19), &(applied, refusals)).within(&("round", round)));
            }
        }
        Ok(())
    })
}

#[test]
fn load_declare_two_hundred_decimal_attributes_one_command_each_and_print_the_rate() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &[Operation::Declare]).await?;
        let clock = Instant::now();
        for _each in 0_i32..200_i32 {
            let command = DeclaringCommand::new(wall.world.received()?, String::from("declares a rate"))?;
            ok(wall.writer.apply(command.declaring(Declare::Fact(rate(8)?))).await, "a decimal declaration")?;
        }
        let seconds = clock.elapsed().as_secs_f64();
        support::say!("LOAD 200 decimal declarations in {seconds:.3} s, {:.1} a second", 200.0_f64 / seconds);
        Ok(())
    })
}
