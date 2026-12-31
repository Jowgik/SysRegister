//! A job of several acts and its repair (docs/design.md section 6, Jobs; founder-rulings.md, 2026-11-29: "B. but make sure they keep
//! promise", "ok"): a refused act of a job is kept as its outcome and the acts before it stand; the repair is a new act, a call whose
//! move carries the grant of the operation it calls; the state permits the move once, so a second repair is refused by its state or
//! by its grant; the job's failure and its repair both stand in the record. The engine holds no job object: the caller sequences the
//! acts. Each refusal is checked by its exact cause beside the good case.

use unit::records::Stateful;
use crate::common::{applied, refused, rows, run};
use crate::scene::{Names, Scene, started, text};
use action::operation::Operation as Primitive;
use base::fact::FactValue;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, Command, Starting};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::writer::job::JobOutcome;
use store::transaction::Column as TransactionColumn;
use support::failure::Failure;
use transaction::Header;
use unit::access::Access;
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::{Entity, Sensitivity};

/// The name of the entity kind of a ticket: it starts open, is repaired once, then may close.
const TICKET: &str = "ticket";
/// The name of the operation kind that repairs a ticket: one State step on the ticket, under the State grant.
const REPAIR: &str = "repair";

/// The kind of a ticket: its state and a label; its steps are open to repaired and repaired to closed, and no other.
fn ticket(names: &Names) -> Result<Entity, Failure> {
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open)
        .and_then(|entity| entity.with(names.label, Sensitivity::NotSensitive))
        .and_then(|entity| entity.then("open", "repaired"))
        .and_then(|entity| entity.then("repaired", "closed"))?)
}

/// The repair: one State step that states the parameter `to` as the ticket's state and `note` as its label, its grant State.
fn repair(names: &Names) -> Result<Operation, Failure> {
    let steps = vec![Bound::state("ticket", &[(names.state, "to"), (names.label, "note")])?];
    let parameters = [("to", ParameterType::Fact(base::fact::FactType::Text)), ("note", ParameterType::Fact(base::fact::FactType::Text)), ("ticket", ParameterType::Unit(String::from(TICKET)))];
    Ok(Operation::declared(&parameters, Primitive::State, steps, &[])?)
}

/// The call of the repair, version 1, under the State grant, by the agent of `world`: the ticket `ticket` to the state "repaired", its
/// label `note`.
fn repairs(world: &crate::common::World, ticket: Uuid, note: &str) -> Result<Command, Failure> {
    let arguments = [("to", FactValue::text("repaired")?), ("note", FactValue::text(note)?)];
    Ok(world.command("repairs the ticket", Vec::new())?.calling_handing(REPAIR, 1, Primitive::State, &arguments, &[("ticket", ticket)])?)
}

/// The scene with the ticket kind and the repair held, and a ticket of the job to start.
async fn held() -> Result<(Scene, Starting), Failure> {
    let scene = Scene::new().await?;
    let version = scene.hold(TICKET, ticket(&scene.names)?).await?;
    let _repair = scene.hold(REPAIR, repair(&scene.names)?).await?;
    let ticket = started(&version)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.label, "new")?);
    Ok((scene, ticket))
}

/// The job: the ticket started, then the ticket stated closed, a step its kind does not name. The first act stands and the second is
/// refused as its own recorded outcome: the transactions of both.
async fn failed_job(scene: &Scene, ticket: &Starting) -> Result<(Uuid, Uuid), Failure> {
    let closes = scene.world.command("closes the open ticket", Vec::new())?.changing(Changing::new(ticket.unit()).stating(text(scene.names.state, "closed")?));
    match scene.writer.job(vec![scene.starts(ticket)?, closes]).await? {
        JobOutcome::Stopped { applied, stopped } => {
            let first = match applied.as_slice() {
                [Outcome::Applied(done)] => done.transaction(),
                other => return Err(Failure::unequal("the acts standing before the stop", "the start alone, Applied", other)),
            };
            let want = Cause::Kind(Rule::StateStepNotAllowed);
            match stopped {
                Outcome::Refused(done) if done.cause() == want => Ok((first, done.transaction())),
                Outcome::Refused(done) => Err(Failure::unrefused(&want, &done.cause()).within("the job's second act, refused as another")),
                Outcome::Applied(done) => Err(Failure::unrefused(&want, &done).within("the job's second act, applied")),
                Outcome::Repeated(done) => Err(Failure::unrefused(&want, &done.cause()).within("the job's second act, repeated and not recorded in full")),
                Outcome::Unproven(refusal) => Err(Failure::unrefused(&want, &refusal).within("the job's second act, unproven")),
            }
        }
        JobOutcome::Whole(outcomes) => Err(Failure::unequal("the job whose second act is refused", "Stopped", &outcomes)),
    }
}

/// The transaction `id` must be in the record with the outcome `want`: applied, or refused with its cause.
fn recorded(headers: &[Header<Cause, base::mark::Read>], id: Uuid, want: &transaction::outcome::Outcome<Cause>, what: &str) -> Result<(), Failure> {
    let header = headers.iter().find(|row| row.id() == id).ok_or_else(|| Failure::missing("transaction of this id in the record", &id).within(what))?;
    if header.outcome() == *want { Ok(()) } else { Err(Failure::unequal("the outcome the record holds", want, &header.outcome()).within(what)) }
}

#[test]
fn atomic_a_jobs_failure_stands_and_its_repair_is_a_new_act_under_its_grant_both_in_the_record() -> Result<(), Failure> {
    run(async {
        let (scene, ticket) = held().await?;
        let (started_by, failed) = failed_job(&scene, &ticket).await?;
        let repaired = applied(scene.writer.apply(repairs(&scene.world, ticket.unit(), "first repair")?).await, "the repair, a new act: open to repaired")?;
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, TransactionColumn::Table).await?;
        recorded(&headers, started_by, &transaction::outcome::Outcome::Applied, "the job's first act")?;
        recorded(&headers, failed, &transaction::outcome::Outcome::Refused(Cause::Kind(Rule::StateStepNotAllowed)), "the job's refused act")?;
        recorded(&headers, repaired.transaction(), &transaction::outcome::Outcome::Applied, "the repair")?;
        if repaired.transaction() == failed || repaired.transaction() == started_by {
            return Err(Failure::unequal("the repair's transaction", "one other than the job's two", &(repaired.transaction(), started_by, failed)));
        }
        Ok(())
    })
}

#[test]
fn enforced_a_second_repair_is_refused_by_its_state_and_by_its_grant() -> Result<(), Failure> {
    run(async {
        let (scene, ticket) = held().await?;
        let (_started_by, _failed) = failed_job(&scene, &ticket).await?;
        let repaired = applied(scene.writer.apply(repairs(&scene.world, ticket.unit(), "first repair")?).await, "the repair: open to repaired")?;
        // By its grant: an agent the first agent starts holds no grant, so its repair is refused before its state is read.
        let outsider = started(&scene.world.agent_kind()?)?.stating(scene.world.active()?);
        let _outsider = applied(scene.writer.apply(scene.starts(&outsider)?).await, "the first agent starts an agent with no grant")?;
        let acting = scene.world.as_agent(&scene.writer, outsider.unit()).await?;
        let ungranted = refused(scene.writer.apply(repairs(&acting, ticket.unit(), "by an agent with no grant")?).await, &fixture::not_granted(), "a second repair by an agent without the State grant")?;
        // By its state: the agent that holds the grant repairs again, with a new label so the act changes a fact; the ticket is
        // repaired, and repaired to repaired is no step its kind names.
        let again = refused(scene.writer.apply(repairs(&scene.world, ticket.unit(), "second repair")?).await, &Cause::Kind(Rule::StateStepNotAllowed), "a second repair by the agent that holds the grant")?;
        // The good case beside it: a step the kind names from the state the repair left.
        let command = scene.world.command("closes the repaired ticket", Vec::new())?.changing(Changing::new(ticket.unit()).stating(text(scene.names.state, "closed")?));
        let closed = applied(scene.writer.apply(command).await, "repaired to closed, a step the kind names")?;
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, TransactionColumn::Table).await?;
        recorded(&headers, repaired.transaction(), &transaction::outcome::Outcome::Applied, "the first repair")?;
        recorded(&headers, ungranted.transaction(), &transaction::outcome::Outcome::Refused(fixture::not_granted()), "the repair without the grant")?;
        recorded(&headers, again.transaction(), &transaction::outcome::Outcome::Refused(Cause::Kind(Rule::StateStepNotAllowed)), "the second repair")?;
        recorded(&headers, closed.transaction(), &transaction::outcome::Outcome::Applied, "the close after the repair")
    })
}
