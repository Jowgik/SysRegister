//! Door 4, commands built to slip a check (design.md section 1, principle 3 and the correctness promise; section 5, "a path lowers
//! one holding and raises another. Each measure sums to zero per act"; section 6, steps 5 and 6; core-rules.md, bars 4, 5 and
//! 7). Every command is built with the engine's public typed path. Each refusal has its good case beside it, and a refused
//! command is read back for the rows it must not have written.

use crate::common::{Attack as _, Mounting as _, Lane, NOTING, SIGNING, STATED, World, applied, denied, one, ok, rows, run, two_walls};
use support::failure::Failure;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use base::id::{self, Uuid};
use base::id as attribute;
use record::fact::{FactRow, Stance};
use base::fact::{FactType, FactValue};
use store::record::fact::FactColumn;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use store::record::start::StartColumn;
use base::text;
use record::value::HoldingRow;
use store::record::value::HoldingColumn;
use engine::cause::Cause;
use transaction::refusal::Refusal as TransactionRefusal;
use engine::command::{ActFact, Changing, Declare, FactAsk, Starting};
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};

fn record(refusal: RecordRefusal) -> Cause {
    Cause::Record(refusal)
}

/// A started unit with a balance of `minor` given by a path from the treasury, whose sides are `sides`.
async fn started(world: &World, writer: &Writer, owe: bool, minor: i64) -> Result<Starting, Failure> {
    let starting = world.valued_starting(World::sides(owe, true))?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started")?;
    if minor != 0 {
        ok(writer.apply(world.change(starting.unit(), minor)?).await, "its balance, by a path")?;
    }
    Ok(starting)
}

async fn balances(lane: &Lane, writer: &Writer, unit: Uuid) -> Result<Vec<i64>, Failure> {
    let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, writer, HoldingColumn::Table).await?;
    Ok(held.iter().filter(|line| line.unit() == unit).map(HoldingRow::balance).collect())
}

#[test]
fn connected_the_same_unit_started_twice_is_refused_in_one_command_and_across_commands() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let starting = world.valued_starting(World::sides(true, true))?;
        let before = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len();
        denied(
            writer.apply(world.command("a unit started twice", Vec::new())?.starting(starting.clone()).starting(starting.clone())).await,
            &record(RecordRefusal::UnitAlreadyStarted),
            "one unit started twice in one command",
        )?;
        if rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len() != before {
            return Err(Failure::unequal("the unit rows after a refused double start", &before, &"another count"));
        }
        // The good case: the unit is started once, and then again.
        ok(writer.apply(world.starts(&starting)?).await, "the unit started once")?;
        denied(writer.apply(world.starts(&starting)?).await, &record(RecordRefusal::UnitAlreadyStarted), "the same unit started in a later command")
    })
}

#[test]
fn correct_a_unit_named_twice_in_one_command_cannot_spend_its_balance_twice() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        // The good case: a unit that may not owe holds 100 and gives 50 and 50, in two changes of one command.
        let good = started(&world, &writer, false, 100).await?;
        let halves = vec![world.path(-50, world.treasury()?, good.unit())?, world.path(-50, world.treasury()?, good.unit())?];
        ok(writer.apply(world.command("two halves", halves)?).await, "100 given in two paths of 50")?;
        if balances(&lane, &writer, good.unit()).await?.iter().any(|balance| *balance < 0) {
            return Err(Failure::unequal("the balances after the good spend", &"none below zero", &balances(&lane, &writer, good.unit()).await?));
        }
        // The attacks: 80 and 80 from 100, in two changes of one command and in two lines of one change.
        let tight = started(&world, &writer, false, 100).await?;
        let from_treasury = vec![world.path(-80, world.treasury()?, tight.unit())?, world.path(-80, world.treasury()?, tight.unit())?];
        denied(
            writer.apply(world.command("two changes", from_treasury)?).await,
            &record(RecordRefusal::HoldingBelowZero),
            "80 and 80 from 100, in two paths of one unit",
        )?;
        // A change holds no line of value now: the second form is the unit's own side of the same two paths, positive from it.
        let from_unit = vec![world.path(80, tight.unit(), world.treasury()?)?, world.path(80, tight.unit(), world.treasury()?)?];
        denied(
            writer.apply(world.command("two lines", from_unit)?).await,
            &record(RecordRefusal::HoldingBelowZero),
            "80 and 80 from 100, in two paths leaving the unit",
        )?;
        let below = balances(&lane, &writer, tight.unit()).await?.iter().filter(|balance| **balance < 0).count();
        if below == 0 { Ok(()) } else { Err(Failure::unequal("FAULT: the balances below zero of a unit that may not owe", &0_i32, &below)) }
    })
}

#[test]
fn correct_value_cannot_enter_a_wall_with_no_path_and_no_unit_to_owe_it() -> Result<(), Failure> {
    // design.md section 5: "Each measure sums to zero per act; sides are checked after it. Value enters only through units declared
    // to owe." A line of +1,000,000 into a unit that may not owe, with no path and no other leg, is a measure that does not sum to
    // zero.
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = started(&world, &writer, false, 0).await?;
        let empty = started(&world, &writer, false, 0).await?;
        // A change holds no line of value now, so value with no path cannot be asked: the closest ask is a path from a unit that
        // may not owe and holds nothing.
        match writer.apply(world.command("value from nowhere", vec![world.path(1_000_000, empty.unit(), unit.unit())?])?).await {
            Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
            Ok(Outcome::Applied(done)) => {
                Err(Failure::unequal("FAULT: 1,000,000 into a unit that may not owe, from nowhere, and its balances", &"not Applied", &(&done, balances(&lane, &writer, unit.unit()).await?)))
            }
        }
    })
}

#[test]
fn isolated_a_change_or_a_path_naming_a_unit_of_another_wall_is_refused() -> Result<(), Failure> {
    run(async {
        let (world, other, lane, writer, there) = two_walls().await?;
        let (ours, theirs) = (started(&world, &writer, true, 10).await?, started(&other, &there, true, 10).await?);
        // The good case: a change and a path among this wall's own units.
        let second = started(&world, &writer, true, 0).await?;
        ok(writer.apply(world.change(ours.unit(), 1)?).await, "a change of an own unit")?;
        ok(writer.apply(world.command("a path", vec![world.path(1, ours.unit(), second.unit())?])?).await, "a path among own units")?;
        let before = balances(&lane, &writer, theirs.unit()).await?;
        denied(
            writer.apply(world.command("a change of another wall's unit", Vec::new())?.changing(Changing::new(theirs.unit()).stating(world.fact("taken")?))).await,
            &record(RecordRefusal::UnitUnknown),
            "a change of another wall's unit",
        )?;
        denied(
            writer.apply(world.command("a path from another wall", vec![world.path(5, theirs.unit(), ours.unit())?])?).await,
            &Cause::Transaction(TransactionRefusal::PathUnitUnknown),
            "a path through another wall's unit",
        )?;
        let after = balances(&lane, &writer, theirs.unit()).await?;
        if after == before { Ok(()) } else { Err(Failure::unequal("FAULT: another wall's balances", &before, &after)) }
    })
}

/// The place a fact is stated at.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    ChangedUnit,
    StartedUnit,
    Trigger,
    Action,
    Transaction,
}

impl Place {
    const ALL: [Self; 5] = [Self::ChangedUnit, Self::StartedUnit, Self::Trigger, Self::Action, Self::Transaction];

    /// A command that states `attribute` with `value` here, on `unit` where a unit is changed.
    fn states(self, world: &World, unit: Uuid, attribute: Uuid, value: FactValue) -> Result<engine::command::Command, Failure> {
        let ask = FactAsk::new(attribute, value.clone(), Stance::Assert);
        let act = ActFact::new(attribute, value);
        // The act states its fact beside a change the round makes, since a round that changes nothing is refused.
        let plain = world.command("states a fact", Vec::new())?.changing(Changing::new(unit).stating(world.fact(&id::issue().to_string())?));
        Ok(match self {
            Self::ChangedUnit => plain.changing(Changing::new(unit).stating(ask)),

            // A start is its own primitive: the command calls one operation (design.md 4.2), so no change comes beside it.
            Self::StartedUnit => world.command("states a fact", Vec::new())?.starting(world.valued_starting(World::sides(true, true))?.stating(ask)),
            Self::Trigger => plain.trigger_stating(act).trigger_under(SIGNING, 1)?,
            // An action fact is stated by an act that calls an operation kind, which describes it, handing in the unit the call states on:
            // no change is beside the call.
            Self::Action => world.notes("states a fact", unit, &id::issue().to_string())?.action_stating(act),
            // A transaction fact is stated by an act that names the transaction kind that describes it.
            Self::Transaction => plain.transaction_stating(act).transaction_under(STATED, 1)?,
        })
    }
}

/// The kind the act that stated a fact at `place` is realized under: an action under the operation kind its act calls, a transaction
/// under the transaction kind its act names, each at version 1; the other places are no act's kind.
async fn realized(lane: &Lane, writer: &Writer, act: Uuid, place: Place) -> Result<(), Failure> {
    match place {
        Place::Action => {
            let actions: Vec<action::Row<base::mark::Read>> = rows(&lane.walls, writer, store::action::Column::Table).await?;
            let action = actions.iter().find(|row| row.transaction() == act).ok_or_else(|| Failure::missing("action of this act", &act))?;
            if action.under().name() == NOTING && action.under().version() == 1 { Ok(()) } else { Err(Failure::unequal("what an action that states a fact is realized under", &(NOTING, 1_i32), &action.under())) }
        }
        Place::Transaction => {
            let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&lane.walls, writer, store::transaction::Column::Table).await?;
            let header = headers.iter().find(|row| row.id() == act).ok_or_else(|| Failure::missing("transaction of this act", &act))?;
            if header.under().name() == STATED && header.under().version() == 1 { Ok(()) } else { Err(Failure::unequal("what a transaction that states a fact is realized under", &(STATED, 1_i32), &header.under())) }
        }
        Place::ChangedUnit | Place::StartedUnit | Place::Trigger => Ok(()),
    }
}

#[test]
fn correct_a_fact_under_an_undeclared_attribute_is_refused_wherever_it_is_stated() -> Result<(), Failure> {
    run(async {
        let number = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(number, StatedLimits::number(1, 10))]);
        let (lane, writer) = one(&mut world).await?;
        let unit = started(&world, &writer, true, 1).await?;
        ok(writer.apply(world.moves_to("moves to the operation kind that states a fact", NOTING, world.noting_kind(&[number])?, &[]).await?).await, "the wall moves to the operation kind")?;
        ok(writer.apply(world.declares_signing(&[number]).await?).await, "the wall moves to the trigger kind")?;
        ok(writer.apply(world.moves_to("moves to the transaction kind that states a fact", STATED, World::stated_kind(&[number])?, &[]).await?).await, "the wall moves to the transaction kind")?;
        for place in Place::ALL {
            // The good case: the declared attribute, a number in its limits, is stated here.
            let done = applied(writer.apply(place.clone().states(&world, unit.unit(), number, FactValue::number(5))?).await, &format!("a declared fact stated at {place:?}"))?;
            realized(&lane, &writer, done.transaction(), place.clone()).await?;
            let facts = rows::<FactRow<base::mark::Read>>(&lane.walls, &writer, FactColumn::Table).await?.len();
            denied(
                writer.apply(place.clone().states(&world, unit.unit(), id::issue(), FactValue::number(5))?).await,
                &Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
                &format!("an undeclared attribute stated at {place:?}"),
            )?;
            let after = rows::<FactRow<base::mark::Read>>(&lane.walls, &writer, FactColumn::Table).await?.len();
            if after != facts {
                return Err(Failure::unequal("the fact rows after a refused undeclared fact stated here", &facts, &after).within(&place));
            }
        }
        Ok(())
    })
}

#[test]
fn correct_a_value_of_the_wrong_type_is_refused_for_every_pair_of_declared_and_stated_type() -> Result<(), Failure> {
    run(async {
        // One attribute for each type sampled below, issued first so that the agent kind describes each of them and the founding act
        // declares it with the limits of its type.
        let limits = [
            StatedLimits::time(0, 10),
            StatedLimits::amount(0, 10),
            StatedLimits::yes_no(0, 1),
            World::any_text(),
            StatedLimits::bytes(0, 10),
            StatedLimits::number(0, 10),
        ];
        let issued: Vec<Uuid> = limits.iter().map(|_each| attribute::issue()).collect();
        let mut world = World::mounting().with_nodes().describes(issued.iter().copied().zip(limits).collect());
        let (_lane, writer) = one(&mut world).await?;
        let unit = started(&world, &writer, true, 1).await?;
        let samples = [
            (FactType::Time, FactValue::time(5)?),
            (FactType::Amount, FactValue::amount(5)?),
            (FactType::YesNo, FactValue::yes_no(true)),
            (FactType::Text, FactValue::text(text::parse("a")?)?),
            (FactType::Bytes, FactValue::bytes(vec![1])?),
            (FactType::Number, FactValue::number(5)),
        ];
        for (place, (declared_type, _sample)) in samples.iter().enumerate() {
            let own = *issued.get(place).ok_or_else(|| Failure::missing("attribute issued for this sampled type", declared_type))?;
            let attribute = own;
            for (stated_type, value) in &samples {
                let command = world.command("states a fact", Vec::new())?.changing(Changing::new(unit.unit()).stating(FactAsk::new(attribute, value.clone(), Stance::Assert)));
                if declared_type == stated_type {
                    ok(writer.apply(command).await, &format!("a {declared_type:?} stated under a {declared_type:?} attribute"))?;
                } else {
                    denied(
                        writer.apply(command).await,
                        &Cause::Declaration(DeclarationRefusal::ValueTypeMismatch),
                        &format!("a {stated_type:?} stated under a {declared_type:?} attribute"),
                    )?;
                }
            }
        }
        Ok(())
    })
}

#[test]
fn correct_a_text_longer_than_its_limits_or_than_a_fact_may_hold_is_refused_and_the_most_is_stated() -> Result<(), Failure> {
    run(async {
        let name = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(name, StatedLimits::text(1, 10, engine::declaration::format::every()))]);
        let (lane, writer) = one(&mut world).await?;
        let unit = started(&world, &writer, true, 1).await?;
        let states = |value: &str| -> Result<engine::command::Command, Failure> {
            Ok(world.command("states a text", Vec::new())?.changing(Changing::new(unit.unit()).stating(FactAsk::new(name, FactValue::text(text::parse(value)?)?, Stance::Assert))))
        };
        ok(writer.apply(states("0123456789")?).await, "a text of the most its declaration allows")?;
        denied(writer.apply(states("01234567890")?).await, &Cause::Fact(FactRefusal::FactTooLong), "a text one character over its declaration")?;
        denied(writer.apply(states("")?).await, &Cause::Fact(FactRefusal::FactTooShort), "an empty text under a declaration of at least one")?;
        denied(writer.apply(states("ab\u{0}cd")?).await, &Cause::Fact(FactRefusal::FactOutsideFormat), "a text with a NUL character, which a text column cannot hold")?;
        // The most a fact holds, in bytes, under the free declaration of the world.
        let most = "a".repeat(text::LIMIT);
        let big = world.command("states the longest text", Vec::new())?.changing(Changing::new(unit.unit()).stating(world.fact(&most)?));
        ok(writer.apply(big).await, "a text of the most a fact holds")?;
        match text::parse(&"a".repeat(text::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("a length one past the most"))?)) {
            Err(base::refusal::Refusal::TextTooLong) => {}
            other => return Err(Failure::unrefused(&base::refusal::Refusal::TextTooLong, &other.map(|text| text.len())).within("a text one byte over the most a fact holds")),
        }
        // Four-byte characters: a quarter of the limit and one more is over it in bytes.
        let wide = "\u{1F600}".repeat(text::LIMIT / 4 + 1);
        match text::parse(&wide) {
            Err(base::refusal::Refusal::TextTooLong) => {}
            other => return Err(Failure::unrefused(&base::refusal::Refusal::TextTooLong, &other.map(|text| text.len())).within("a text of four-byte characters over the most a fact holds")),
        }
        // The refused commands left no fact of their own: the units' facts are the two applied.
        let facts = rows::<FactRow<base::mark::Read>>(&lane.walls, &writer, FactColumn::Table).await?.len();
        // The treasury every wall of the tests starts states two facts of its own, its state and a name; the unit's start states two.
        if facts == 6 { Ok(()) } else { Err(Failure::unequal("the fact rows after two applied texts, the unit's start facts and the treasury's", &6_i32, &facts)) }
    })
}

#[test]
fn correct_a_line_in_a_measure_no_transaction_declared_is_refused() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = started(&world, &writer, true, 5).await?;
        let stray = id::issue();
        let undeclared = record::path::Move::declared(stray, World::amount(1)?, world.treasury()?, unit.unit())?;
        let before = balances(&lane, &writer, unit.unit()).await?;
        denied(
            writer.apply(world.command("a line in a measure nobody declared", vec![undeclared])?).await,
            &Cause::Declaration(DeclarationRefusal::MeasureNotDeclared),
            "a line in an undeclared measure",
        )?;
        let after = balances(&lane, &writer, unit.unit()).await?;
        if after == before { Ok(()) } else { Err(Failure::unequal("the balances after a refused line", &before, &after)) }
    })
}

#[test]
fn deterministic_a_time_before_the_last_is_refused_and_writes_no_row() -> Result<(), Failure> {
    run(async {
        // The times of a first run, given to a second database in reverse: the second command is dated before the first.
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = crate::common::founded(&mut world, Clock::System).await?;
        let first: Vec<engine::command::Command> = vec![world.bootstrap()?.into(), world.starts(&world.valued_starting(World::sides(true, true))?)?];
        let mut outcomes = Vec::new();
        for command in &first {
            outcomes.push(writer.apply(command.clone()).await?);
        }
        let by = crate::common::recorded(&lane.walls, &writer).await?;
        let second = lane.sharing().await?;
        outcomes.reverse();
        // The founding act keeps the first time: the replayed clock gives it, then the commands' times in reverse.
        let mut times = vec![world.founded()?];
        times.extend(outcomes);
        let replay = second.refound(&world, &by, Clock::Replay(times)).await?;
        let first_command: engine::command::Command = first.first().cloned().ok_or_else(|| Failure::missing("first command", &first.len()))?;
        let next: engine::command::Command = first.get(1).cloned().ok_or_else(|| Failure::missing("second command", &first.len()))?;
        // The good case: the first command takes the later time and is applied.
        let _applied = replay.apply(first_command).await?;
        let held = rows::<Start<base::mark::Read>>(&second.walls, &replay, StartColumn::Table).await?.len();
        let _refused = crate::common::refused(replay.apply(next).await, &Cause::Unit(base::refusal::Refusal::ClockWentBack), "a command dated before the wall's last")?;
        let after = rows::<Start<base::mark::Read>>(&second.walls, &replay, StartColumn::Table).await?.len();
        if held == after { Ok(()) } else { Err(Failure::unequal("the unit rows after a command refused for its time", &held, &after)) }
    })
}

#[test]
fn correct_an_amount_past_the_range_is_refused_whatever_door_it_comes_by() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        match base::amount::parse_minor(i64::MIN) {
            Err(base::refusal::Refusal::AmountOutOfRange) => {}
            other => return Err(Failure::unrefused(&base::refusal::Refusal::AmountOutOfRange, &other)),
        }
        // The good case: a unit that holds the most an amount can be, given to a unit that holds nothing, and back.
        let full = started(&world, &writer, true, i64::MAX).await?;
        let empty = started(&world, &writer, true, 0).await?;
        ok(writer.apply(world.command("the most, moved", vec![world.path(i64::MAX, full.unit(), empty.unit())?])?).await, "the most an amount can be, moved by a path")?;
        ok(writer.apply(world.command("the most, moved back", vec![world.path(i64::MAX, empty.unit(), full.unit())?])?).await, "and moved back by a path")?;
        // The attacks: one more than the most, as a line and as two lines of one change that add past it.
        let before = balances(&lane, &writer, full.unit()).await?;
        denied(writer.apply(world.change(full.unit(), 1)?).await, &record(RecordRefusal::AmountOverflow), "a balance of the most plus one")?;
        denied(
            writer.apply(world.command("two lines", vec![world.path(i64::MAX, world.treasury()?, full.unit())?, world.path(i64::MAX, world.treasury()?, full.unit())?])?).await,
            &record(RecordRefusal::AmountOverflow),
            "two lines of the most in one change",
        )?;
        let after = balances(&lane, &writer, full.unit()).await?;
        if after == before { Ok(()) } else { Err(Failure::unequal("the balances after a refused overflow", &before, &after)) }
    })
}

#[test]
fn correct_a_blank_reason_and_a_reason_the_store_cannot_hold_are_not_applied_and_the_writer_goes_on() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = started(&world, &writer, true, 1).await?;
        // Decided 2026-11-13e (3): a reason is checked once where a command is built, so a command with a blank reason, or one
        // the store cannot hold, is not built and never reaches the writer.
        let held = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len();
        match engine::command::Command::new(world.received()?, String::new(), Vec::new()) {
            Err(engine::refusal::Refusal::Transaction(TransactionRefusal::ReasonBlank)) => {}
            other => return Err(Failure::unrefused(&TransactionRefusal::ReasonBlank, &other)),
        }
        // A NUL byte cannot be stored in a text column: refused with its own code where the command is built.
        match engine::command::Command::new(world.received()?, String::from("a\u{0}b"), Vec::new()) {
            Err(engine::refusal::Refusal::Transaction(TransactionRefusal::Unit(base::refusal::Refusal::TextHoldsNul))) => {}
            other => return Err(Failure::unrefused(&base::refusal::Refusal::TextHoldsNul, &other)),
        }
        if rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len() != held {
            return Err(Failure::unequal("the unit rows after a command with an unstorable reason", &held, &"another count"));
        }
        ok(writer.apply(world.change(unit.unit(), 1)?).await, "the writer after the refused reason")
    })
}

#[test]
fn correct_a_fact_of_an_attribute_the_kind_does_not_describe_is_refused_wherever_it_is_stated_and_writes_no_row() -> Result<(), Failure> {
    // The strict side of the world's kinds: the agent kind and the node kind describe their own attributes, and a declared attribute
    // beside them is refused with JG1205 in a start, in a change of a unit and in a node begun, each beside its good case.
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let stranger = attribute::issue();
        let declaration = FactDeclaration::parse(&stranger.to_string(), &World::any_text())?;
        ok(writer.apply(world.declaring("declares an attribute no kind describes")?.declaring(Declare::Fact(declaration))).await, "the stranger declared")?;
        let cause = Cause::Kind(engine::kind_rules::refusal::Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        let unit = started(&world, &writer, true, 1).await?;
        let starts = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len();
        let facts = rows::<FactRow<base::mark::Read>>(&lane.walls, &writer, FactColumn::Table).await?.len();
        let node_facts = rows::<node::FactRow<base::mark::Read>>(&lane.walls, &writer, store::node::FactColumn::Table).await?.len();
        let said = |value: &str| -> Result<FactAsk, Failure> { Ok(FactAsk::new(stranger, FactValue::text(text::parse(value)?)?, Stance::Assert)) };
        let other = world.valued_starting(World::sides(true, true))?.stating(said("a start")?);
        denied(writer.apply(world.starts(&other)?).await, &cause, "a start stating an attribute its kind does not describe")?;
        let change = world.command("states the stranger", Vec::new())?.changing(Changing::new(unit.unit()).stating(said("a change")?));
        denied(writer.apply(change).await, &cause, "a change stating an attribute the unit's kind does not describe")?;
        let begins = world.command("a node stating the stranger", Vec::new())?;
        let node = node::link::Beginning::by(world.wall, begins.transaction(), 0, &unit, crate::common::node_under()?)?
            .stating(crate::common::node_open()?)
            .stating(node::fact::Ask::Fact { attribute: stranger, value: FactValue::text(text::parse("a node")?)? });
        denied(writer.apply(begins.beginning(node)).await, &cause, "a node begun stating an attribute its kind does not describe")?;
        if rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len() != starts {
            return Err(Failure::unequal("the unit rows after a refused start", &starts, &"another count"));
        }
        let after = rows::<FactRow<base::mark::Read>>(&lane.walls, &writer, FactColumn::Table).await?;
        if after.len() != facts || after.iter().any(|row| row.attribute() == stranger) {
            return Err(Failure::unequal("the fact rows after the refusals, none stating the stranger", &(facts, stranger), &(after.len(), &after)));
        }
        let nodes: Vec<node::FactRow<base::mark::Read>> = rows(&lane.walls, &writer, store::node::FactColumn::Table).await?;
        if nodes.len() != node_facts {
            return Err(Failure::unequal("the node fact rows after the refusals", &node_facts, &nodes.len()));
        }
        Ok(())
    })
}
