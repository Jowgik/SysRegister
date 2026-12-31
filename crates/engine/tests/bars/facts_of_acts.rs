//! The facts of a trigger, an action and a transaction (founder-rulings.md#atoms-and-units, 2026-11-12: "state and facts are
//! also required.", "not checked fails my enforced test."): each is stated through the command's typed path
//! (`ActFact`, `Command::trigger_stating`, `action_stating`, `transaction_stating`) and held to the wall's declaration by the one
//! check a record's and a node's facts meet. A declared fact is written in its facts table and in the leaf of its unit (the
//! seal's verification recomputes each leaf from the rows of the facts table and finds a leaf that left a fact out); an
//! undeclared fact is refused JG056, a fact of another type JG060, a fact outside its limits its limit code (JG082, JG083),
//! and each refusal is recorded and writes no fact.

use crate::common::{Bars as _, Failure, Project as _, Lane, World, count, ok, one, refused, rows, run};
use engine::writer::Writer;
use action::fact::Row as ActionFactRow;
use store::action::fact::Column as ActionFactColumn;
use base::fact::Fact;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use base::id as attribute;
use base::fact::FactValue;
use base::id::Uuid;
use transaction::fact::Row as TransactionFactRow;
use store::transaction::fact::Column as TransactionFactColumn;
use engine::cause::Cause;
use trigger::fact::Row as TriggerFactRow;
use store::trigger::fact::Column as TriggerFactColumn;
use engine::command::{ActFact, Command, Declare};
use seal::publish::Publication;

/// The unit of an act whose facts are stated: the three the command can state facts of.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Act {
    Trigger,
    Action,
    Transaction,
}

impl Act {
    const ALL: [Self; 3] = [Self::Trigger, Self::Action, Self::Transaction];

    /// The command, stating `fact` of this unit.
    fn states(self, command: Command, fact: ActFact) -> Command {
        match self {
            Self::Trigger => command.trigger_stating(fact),
            Self::Action => command.action_stating(fact),
            Self::Transaction => command.transaction_stating(fact),
        }
    }

    /// The facts of this unit's table that name `attribute`, as the store holds them.
    async fn stored(self, lane: &Lane, writer: &Writer, attribute: Uuid) -> Result<Vec<Fact>, Failure> {
        let facts: Vec<Fact> = match self {
            Self::Trigger => {
                let held: Vec<TriggerFactRow<'_, base::mark::Read>> = rows(&lane.walls, writer, TriggerFactColumn::Table).await?;
                held.into_iter().map(TriggerFactRow::into_fact).collect()
            }
            Self::Action => {
                let held: Vec<ActionFactRow<'_, base::mark::Read>> = rows(&lane.walls, writer, ActionFactColumn::Table).await?;
                held.into_iter().map(ActionFactRow::into_fact).collect()
            }
            Self::Transaction => {
                let held: Vec<TransactionFactRow<'_, base::mark::Read>> = rows(&lane.walls, writer, TransactionFactColumn::Table).await?;
                held.into_iter().map(TransactionFactRow::into_fact).collect()
            }
        };
        Ok(facts.into_iter().filter(|fact| fact.attribute() == attribute).collect())
    }

    /// How many rows this unit's facts table holds.
    async fn held(self, lane: &Lane, writer: &Writer) -> Result<i64, Failure> {
        match self {
            Self::Trigger => count(&lane.walls, writer, TriggerFactColumn::Table).await,
            Self::Action => count(&lane.walls, writer, ActionFactColumn::Table).await,
            Self::Transaction => count(&lane.walls, writer, TransactionFactColumn::Table).await,
        }
    }
}

/// The least and the most a declared number may be.
const LEAST: i64 = 1;
const MOST: i64 = 10;

/// A wall that declares one attribute as a number from `LEAST` to `MOST`.
async fn declared() -> Result<(World, Lane, Writer, Uuid), Failure> {
    let mut world = World::mounting();
    let (lane, writer) = one(&mut world).await?;
    let attribute = attribute::issue();
    let limits = StatedLimits::number(LEAST, MOST);
    let declaration = FactDeclaration::parse(&attribute.to_string(), &limits)?;
    ok(writer.apply(world.declaring("declares a number")?.declaring(Declare::Fact(declaration))).await, "the wall declares a number")?;
    Ok((world, lane, writer, attribute))
}

/// The name of the operation kind the action's act calls, and of the transaction kind the transaction's act names: each describes the
/// declared attribute (design.md section 4: a unit's facts are the fact kinds of its unit kind), so the fact is stated on a unit whose
/// kind names it.
const NOTING: &str = "noting";
const STAMPING: &str = "stamping";

/// The name of the signed trigger kind the trigger's act names: it describes the declared attribute too, and the wall takes it by its
/// move act, as every kind (founder, 2026-12-17: the old door retired).
const SIGNING: &str = "signing";

/// As `declared`, and the wall holds an operation kind, a transaction kind and a signed trigger kind that describe the attribute, each
/// carried by an act of its own: the one place a fact of an action, a transaction or a trigger is judged (the generic kinds of the
/// crates name no attribute, so an act that states a fact names the kind that describes it).
async fn declared_in_kinds() -> Result<(World, Lane, Writer, Uuid), Failure> {
    let (world, lane, writer, attribute) = declared().await?;
    let limits = StatedLimits::number(LEAST, MOST);
    let declaration = FactDeclaration::parse(&attribute.to_string(), &limits)?;
    let described = [(attribute, unit::records::Sensitivity::NotSensitive)];
    let steps = vec![unit::operations::Bound::start("noted", World::valued_name(&World::sides(true, true)), &[])?];
    let noting = unit::operations::Operation::declared(&[], action::operation::Operation::Start, steps, &described)?;
    let stamping = unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Value, unit::transactions::Effect::Fact], &described)?;
    ok(writer.apply(world.moves_to_act_kind(&declaration, &world.version_of(NOTING, noting)?).await?).await, "the wall moves to an operation kind that describes the attribute")?;
    ok(writer.apply(world.moves_to_act_kind(&declaration, &world.version_of(STAMPING, stamping)?).await?).await, "the wall moves to a transaction kind that describes the attribute")?;
    let signing = unit::triggers::Trigger::new(unit::triggers::Origin::Signed).with(attribute, unit::records::Sensitivity::NotSensitive)?;
    ok(writer.apply(world.moves_to_act_kind(&declaration, &world.version_of(SIGNING, signing)?).await?).await, "the wall moves to a trigger kind that describes the attribute")?;
    Ok((world, lane, writer, attribute))
}

/// A command that states `fact` of `act`, the act under the kind of its unit that describes the attribute: the action's act calls the
/// operation kind, whose step starts the unit; the transaction's act names its transaction kind and starts a unit; the trigger's starts a unit.
fn asking_in_kinds(world: &World, act: Act, fact: ActFact) -> Result<Command, Failure> {
    match act {
        Act::Trigger => Ok(asking(world, act, fact)?.trigger_under(SIGNING, 1)?),
        Act::Action => Ok(world
            .command("calls the operation kind", Vec::new())?
            .calling(NOTING, 1, action::operation::Operation::Start, &[])
            .map(|called| act.states(called, fact))?),
        Act::Transaction => Ok(asking(world, act, fact)?.transaction_under(STAMPING, 1)?),
    }
}

/// A command that starts a unit and states `fact` of `act`.
fn asking(world: &World, act: Act, fact: ActFact) -> Result<Command, Failure> {
    Ok(act.states(world.start(World::sides(true, true))?.0, fact))
}

async fn verified(lane: &Lane, writer: &Writer, what: &str) -> Result<(), Failure> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await?;
    if report.findings().is_empty() { Ok(()) } else { Err(Failure::unequal("the findings of the wall", "none", report.findings()).within(what)) }
}

#[test]
fn correct_a_declared_fact_of_a_trigger_an_action_and_a_transaction_is_written_in_its_table_and_its_leaf() -> Result<(), Failure> {
    run(async {
        for act in Act::ALL {
            let (world, lane, writer, attribute) = declared_in_kinds().await?;
            let before = act.clone().held(&lane, &writer).await?;
            ok(writer.apply(asking_in_kinds(&world, act.clone(), ActFact::new(attribute, FactValue::number(MOST)))?).await, "a declared fact is applied")?;
            let stored = act.clone().stored(&lane, &writer, attribute).await?;
            match stored.as_slice() {
                [fact] if fact.value() == &FactValue::number(MOST) => {}
                other => return Err(Failure::unequal("the one number the facts table holds", &MOST, other).within(&act)),
            }
            let grown = before.checked_add(1).ok_or(Failure::overflow("a count of facts"))?;
            let after = act.clone().held(&lane, &writer).await?;
            if after != grown {
                return Err(Failure::unequal("the rows of the facts table, the one fact more", &grown, &after).within(&act));
            }
            // The verification recomputes the leaf of the trigger, the action and the transaction from the rows of the facts
            // table and compares it with the stored leaf: a leaf that left the fact out is a finding.
            verified(&lane, &writer, &format!("{act:?} with a fact")).await?;
        }
        Ok(())
    })
}

#[test]
fn correct_an_undeclared_fact_of_an_act_is_refused_with_jg056_and_recorded() -> Result<(), Failure> {
    run(async {
        for act in Act::ALL {
            let (world, lane, writer, _declared) = declared().await?;
            let before = act.clone().held(&lane, &writer).await?;
            let undeclared = attribute::issue();
            let done = refused(
                writer.apply(asking(&world, act.clone(), ActFact::new(undeclared, FactValue::number(MOST)))?).await,
                &Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
                "an undeclared fact is refused",
            )?;
            if done.cause().code() != "JG056" {
                return Err(Failure::unequal("the refusal's code", "JG056", done.cause().code()).within(&act));
            }
            let (after, stored) = (act.clone().held(&lane, &writer).await?, act.clone().stored(&lane, &writer, undeclared).await?);
            if after != before || !stored.is_empty() {
                return Err(Failure::unequal("the rows of the facts table after a refused fact, none of its attribute", &before, &(after, &stored)).within(&act));
            }
            verified(&lane, &writer, &format!("{act:?} refused undeclared")).await?;
        }
        Ok(())
    })
}

#[test]
fn correct_a_fact_of_another_type_than_declared_is_refused_with_jg060() -> Result<(), Failure> {
    run(async {
        for act in Act::ALL {
            let (world, lane, writer, attribute) = declared().await?;
            let before = act.clone().held(&lane, &writer).await?;
            let done = refused(
                writer.apply(asking(&world, act.clone(), ActFact::new(attribute, FactValue::yes_no(true)))?).await,
                &Cause::Declaration(DeclarationRefusal::ValueTypeMismatch),
                "a yes or no where a number is declared",
            )?;
            if done.cause().code() != "JG060" {
                return Err(Failure::unequal("the refusal's code", "JG060", done.cause().code()).within(&act));
            }
            let after = act.clone().held(&lane, &writer).await?;
            if after != before {
                return Err(Failure::unequal("the rows of the facts table after a refused fact", &before, &after).within(&act));
            }
            verified(&lane, &writer, &format!("{act:?} refused of another type")).await?;
        }
        Ok(())
    })
}

#[test]
fn correct_a_fact_outside_its_declared_limits_is_refused_with_its_limit_code() -> Result<(), Failure> {
    run(async {
        for act in Act::ALL {
            let (world, lane, writer, attribute) = declared().await?;
            let before = act.clone().held(&lane, &writer).await?;
            let above = MOST.checked_add(1).ok_or(Failure::overflow("a number outside its range"))?;
            let below = LEAST.checked_sub(1).ok_or(Failure::overflow("a number outside its range"))?;
            let cases = [(above, FactRefusal::FactAboveRange, "JG083"), (below, FactRefusal::FactBelowRange, "JG082")];
            for (value, limit, code) in cases {
                let done = refused(
                    writer.apply(asking(&world, act.clone(), ActFact::new(attribute, FactValue::number(value)))?).await,
                    &Cause::Fact(limit),
                    "a number outside its range",
                )?;
                if done.cause().code() != code {
                    return Err(Failure::unequal("the refusal's code", code, done.cause().code()).within(&act));
                }
            }
            let after = act.clone().held(&lane, &writer).await?;
            if after != before {
                return Err(Failure::unequal("the rows of the facts table after a refused fact", &before, &after).within(&act));
            }
            verified(&lane, &writer, &format!("{act:?} refused outside its limits")).await?;
        }
        Ok(())
    })
}
