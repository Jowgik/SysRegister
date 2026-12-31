//! Audited (bar 10): every change and every refusal shows its trigger, its agent, its action and its reason. A transaction
//! names its trigger, and its agent and action are the trigger's, so no command can state another agent than the one the
//! origin proved; its reason is the one the command stated; a refusal carries its cause. A trigger not proven is not a
//! transaction and is held nowhere (founder-rulings.md#transaction, "1. is ok.").

use crate::common::{Failure, Mounting as _, World, founded, rows, run, triggers};
use crate::common::{applied, lane, ok, one, recorded, refused};
use base::refusal::Refusal as UnitRefusal;
use base::fact::FactValue;
use base::text;
use record::fact::Stance;
use engine::bind::Param;
use engine::cause::{Cause, Held};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use sqlx::postgres::PgPoolOptions;
use store::record::start::StartColumn;
use store::stored::Cell;
use engine::command::{Changing, Command, FactAsk};
use engine::outcome::Outcome;
use std::collections::BTreeMap;
use store::transaction::Column;

use base::id::{self, Uuid};
use transaction::Header;

#[test]
fn audited_every_change_and_every_refusal_shows_trigger_agent_action_and_reason() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let open = World::sides(true, true);
        let (start_shop, start_till, start_tight) =
            (world.valued_starting(open.clone())?, world.valued_starting(open.clone())?, world.valued_starting(World::sides(false, true))?);
        let (shop, till, tight) = (start_shop.unit(), start_till.unit(), start_tight.unit());
        let sale = vec![world.path(5, shop, till)?, world.path(-5, till, shop)?];
        let single = vec![world.path(5, shop, till)?];
        let mut commands: Vec<(Command, &str)> = vec![(world.bootstrap()?.into(), "declares what the units of the tests state and hold")];
        for moving in world.moves_to_valued_kinds().await? {
            commands.push((moving, "moves to a kind of a unit that holds value"));
        }
        commands.extend([
            (world.opens_treasury()?, "starts the treasury"),
            (world.starts(&start_shop)?, "start"),
            (world.starts(&start_till)?, "start"),
            (world.starts(&start_tight)?, "start"),
            (world.change(tight, 1)?, "change"),
            (world.command("a sale", sale)?, "a sale"),
            (world.command("a sale", single)?, "a sale"),
            (world.change(id::issue(), 1)?, "change"),
            (world.change(tight, -2)?, "change"),
            (world.change(shop, 2)?, "change"),
            // An act that states a fact of an attribute no declaration stands for: it names the State operation (a proven act), its
            // effect is the Fact the transaction kind allows, and the declaration check refuses it (JG056), recorded like any refusal.
            (world.command("empty", Vec::new())?.changing(Changing::new(shop).stating(FactAsk::new(id::issue(), FactValue::text(text::parse("an undeclared one")?)?, Stance::Assert))), "empty"),
        ]);
        let mut heard: BTreeMap<Uuid, Outcome> = BTreeMap::new();
        let mut reasons: BTreeMap<Uuid, &str> = BTreeMap::new();
        // The founding act was applied with the wall's founding: it is told and stated like the commands after it.
        let _founded = heard.insert(world.founding()?.transaction(), world.founded()?);
        let _founding_reason = reasons.insert(world.founding()?.transaction(), "founds the wall");
        for (command, reason) in &commands {
            let outcome = writer.apply(command.clone()).await?;
            let _first = heard.insert(command.transaction(), outcome);
            let _stated = reasons.insert(command.transaction(), *reason);
        }
        let forged = Command::new(
            world.received_with(world.forged_key()?)?,
            String::from("forged"),
            Vec::new(),
        )?;
        match writer.apply(forged).await? {
            Outcome::Unproven(_) => {}
            proven @ (Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_)) => return Err(Failure::unequal("a forged trigger", "unproven", &proven)),
        }

        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&lane.walls, &writer, Column::Table).await?;
        let triggers = triggers(&lane.walls, &writer).await?;
        let proven = commands.len() + 1;
        if headers.len() != proven || triggers.len() != proven {
            return Err(Failure::unequal("the headers and the triggers, one each a proven command", &proven, &(headers.len(), triggers.len())));
        }
        let act_nodes: Vec<action::node::Row<Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        let mut refusals = 0_usize;
        for header in &headers {
            let trigger = triggers
                .iter()
                .find(|held| held.id() == header.trigger())
                .ok_or_else(|| Failure::missing("trigger held of the transaction", &(header.id(), header.trigger())))?;
            // The claim names the action of the operation the act called (design.md E1); an act that called no single
            // operation is the signer's own action.
            let act = act_nodes.iter().find(|row| row.transaction() == header.id()).ok_or_else(|| Failure::missing("act node of the transaction", &header.id()))?;
            let expected = match act.called() {
                action::operation::Called::One(operation) => operation.action()?,
                action::operation::Called::Many(operations) => action::operation::Called::<Cause>::Many(operations).claimed_action()?,
                action::operation::Called::NoSingleOne | action::operation::Called::Unheld(_) => world.action,
            };
            if trigger.agent() != world.agent || trigger.action() != expected {
                return Err(Failure::unequal("the agent and the action of a transaction's trigger, the action its act's operation", &(world.agent, expected), &(trigger.agent(), trigger.action())));
            }
            if trigger.time() != header.time() {
                return Err(Failure::unequal("the time of a trigger, its transaction's: the clock has one source", &header.time(), &trigger.time()));
            }
            let stated = reasons.get(&header.id()).ok_or_else(|| Failure::missing("command that asked for the transaction", &header.id()))?;
            if header.reason() != *stated {
                return Err(Failure::unequal("the reason of a transaction, the one stated", *stated, header.reason()));
            }
            let told = heard.get(&header.id()).ok_or_else(|| Failure::missing("answer of the writer for the transaction", &header.id()))?;
            let held = match (header.outcome(), told) {
                (transaction::outcome::Outcome::<Cause>::Applied, Outcome::Applied(_)) => true,
                (transaction::outcome::Outcome::<Cause>::Refused(cause), Outcome::Refused(answer)) => {
                    refusals = refusals.checked_add(1).ok_or(Failure::overflow("a count of refusals"))?;
                    cause == answer.cause()
                }
                (transaction::outcome::Outcome::<Cause>::Applied, Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_))
                | (transaction::outcome::Outcome::<Cause>::Refused(_), Outcome::Applied(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => false,
            };
            if !held {
                return Err(Failure::unequal("the recorded outcome, what the caller was told", told, &header.outcome()));
            }
        }
        if refusals == 3 { Ok(()) } else { Err(Failure::unequal("the refusals recorded, those sent (a path alone is applied since design.md section 5)", &3_i32, &refusals)) }
    })
}

/// The refusal the caller was told, `told`, read back from the record: it is the transaction of the command, it carries the
/// cause the caller was told and the reason the command stated, and it names a trigger the wall holds, proven for the world's agent.
async fn shows_its_trigger_and_cause(walls: &Walls, by: &Writer, world: &World, command: &Command, reason: &str, told: &engine::outcome::Refused, cause: Cause) -> Result<(), Failure> {
    let headers: Vec<Header<Cause, base::mark::Read>> = rows(walls, by, Column::Table).await?;
    let header = headers.iter().find(|header| header.id() == command.transaction()).ok_or_else(|| Failure::missing("transaction the refusal wrote", &command.transaction()))?;
    if header.id() != told.transaction() || header.outcome() != transaction::outcome::Outcome::<Cause>::Refused(cause.clone()) {
        return Err(Failure::unequal("the recorded transaction and its outcome, the refusal the caller was told", &(told.transaction(), cause), &(header.id(), header.outcome())));
    }
    if header.reason() != reason {
        return Err(Failure::unequal("the refusal's reason, the one stated", reason, header.reason()));
    }
    let held = triggers(walls, by).await?;
    let trigger = held.iter().find(|trigger| trigger.id() == header.trigger()).ok_or_else(|| Failure::missing("trigger the wall holds of the refusal", &header.trigger()))?;
    if trigger.agent() != world.agent {
        return Err(Failure::unequal("the agent the refusal shows, the one the origin proved", &world.agent, &trigger.agent()));
    }
    Ok(())
}

#[test]
fn audited_the_refusal_of_a_command_on_a_held_out_unit_names_its_trigger_and_cause() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (start, unit) = world.start(World::sides(false, true))?;
        ok(writer.apply(start).await, "the unit is started")?;
        // The unit's start row is changed outside the engine, and the audit holds the unit out.
        let (sql, values) = Query::update()
            .table(StartColumn::Table)
            .value(StartColumn::Owe, Expr::val(Cell::Int(record::value::Permit::Allowed.number()).value()))
            .and_where(Expr::col(StartColumn::Unit).eq(Expr::val(Cell::Id(unit).value())))
            .build(PostgresQueryBuilder);
        let pool = PgPoolOptions::new().max_connections(1).connect(&lane.url).await?;
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let _changed = query.execute(&pool).await?;
        let held = writer.restore().await?;
        if held.len() != 1 {
            return Err(Failure::unequal("the units the audit of the changed row holds out", &1, &held));
        }
        let command = world.change(unit, 1)?;
        let cause = Cause::Held(Held::UnitHeldOut);
        let told = refused(writer.apply(command.clone()).await, &cause, "a command on the held unit")?;
        shows_its_trigger_and_cause(&lane.walls, &writer, &world, &command, "change", &told, cause).await
    })
}

#[test]
fn audited_the_refusal_of_a_time_before_the_last_names_its_trigger_and_cause() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let open = World::sides(true, true);
        // The times of an earlier record, the last two swapped, so the third command's time is before the wall's last.
        let earlier = lane().await?;
        let system = earlier.found(&mut world, Clock::System).await?;
        let mut answered = vec![world.founded()?, system.apply(world.bootstrap()?).await?];
        for moving in world.moves_to_valued_kinds().await? {
            answered.push(system.apply(moving).await?);
        }
        for _command in 0_i32..3_i32 {
            answered.push(system.apply(world.start(open.clone())?.0).await?);
        }
        // The last two of the answers swapped, wherever the boot's own commands put them.
        let last = answered.len().checked_sub(1).ok_or_else(|| Failure::missing("answer to swap", &answered))?;
        answered.swap(last.checked_sub(1).ok_or_else(|| Failure::missing("second answer to swap the last with", &last))?, last);
        let replay = earlier.sharing().await?;
        let by = recorded(&earlier.walls, &system).await?;
        let writer: Writer = replay.refound(&world, &by, Clock::Replay(answered)).await?;
        world.boot(&writer).await?;
        let _time_10 = applied(writer.apply(world.start(open.clone())?.0).await, "time 10")?;
        let _time_20 = applied(writer.apply(world.start(open.clone())?.0).await, "time 20")?;
        let command: Command = world.start(open)?.0;
        let cause = Cause::Unit(UnitRefusal::ClockWentBack);
        let told = refused(writer.apply(command.clone()).await, &cause, "time 15 after 20")?;
        shows_its_trigger_and_cause(&replay.walls, &writer, &world, &command, "start", &told, cause).await
    })
}
