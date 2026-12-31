//! Every answer of a refused move names the units that block it (design.md 4.7: "a move, or a new version, is refused while any unit or
//! node breaks it, and the refusal names each one"; founder, 2026-11-27: "refusal without suggestion is worthless"): the first refusal,
//! the same refusal again, which its repeat row alone records (Decided 2026-11-14b, A and B), and a retry of either, before a restart
//! and after it. A first refusal's record holds its units and a repeat's row holds none. Each check runs on a database of its own on the server `DATABASE_URL`
//! names; no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, Command, Starting};
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::refusal::Rule;
use engine::outcome::{Outcome, Refused, Repeated};
use engine::refusal::Refusal;
use engine::repeat::RepeatColumn;
use engine::writer::{Clock, Writer};
use fixture::carry::{Carrier as _, declares};
use fixture::lane::{Founded, Lane, connect, count, found, lane_under, recorded};
use fixture::listing::{listing, stated, stepping};
use fixture::outcome::{ok, refused, run};
use fixture::world::World;
use support::failure::{Failure, same};
use unit::records::Entity;
use unit::shelf::{Shelf, Version};

const MOVE: Cause = Cause::Kind(Rule::MoveBreaksUnit);

/// A wall that holds version 1 of "listing", with two units in sold, and the two later versions its project declared, each of which
/// drops sold.
struct Stuck {
    lane: Lane,
    founded: Founded,
    later: [(Version<Entity>, Declaring); 2],
    sold: Vec<Uuid>,
}

impl Stuck {
    async fn made() -> Result<Self, Failure> {
        let lane = lane_under(16, engine::keys::empty()).await?;
        let founded = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let project = founded.project.as_deref().ok_or_else(|| Failure::missing("project of the founded wall", &founded.world.wall))?;
        let state = founded.world.attribute;
        let shelf = Shelf::<Entity>::of(project.world.wall);
        let (shelf, first) = shelf.declared("listing", listing(state, &[("open", "sold"), ("sold", "open")])?)?;
        let (shelf, second) = shelf.declared("listing", listing(state, &[("open", "held")])?)?;
        let (_shelf, third) = shelf.declared("listing", listing(state, &[("open", "held"), ("held", "open")])?)?;
        let first_sealed = declares(&lane.walls, project, &first).await?;
        let second_sealed = declares(&lane.walls, project, &second).await?;
        let third_sealed = declares(&lane.walls, project, &third).await?;
        ok(founded.writer.apply(founded.world.carries(&first, first_sealed)?).await, "the wall moves to version 1")?;
        let mut sold = Vec::new();
        for _each in 0_i32..2_i32 {
            let start = Starting::of_version(&first)?.stating(stated(state, "open")?);
            ok(founded.writer.apply(founded.world.starts(&start)?).await, "a listing starts")?;
            ok(founded.writer.apply(stepping(&founded.world, start.unit(), "sold")?).await, "a listing is sold")?;
            sold.push(start.unit());
        }
        sold.sort();
        Ok(Self { lane, founded, later: [(second, second_sealed), (third, third_sealed)], sold })
    }

    /// A new command that moves the wall to version 2.
    fn to_second(&self) -> Result<Command, Failure> {
        let [(version, sealed), _third] = &self.later;
        self.founded.world.carries(version, sealed.clone())
    }

    /// A new command that moves the wall to version 3.
    fn to_third(&self) -> Result<Command, Failure> {
        let [_second, (version, sealed)] = &self.later;
        self.founded.world.carries(version, sealed.clone())
    }

    /// How many transactions and how many repeat rows the wall holds.
    async fn held(&self) -> Result<(i64, i64), Failure> {
        let (walls, writer) = (&self.lane.walls, &self.founded.writer);
        Ok((count(walls, writer, store::transaction::Column::Table).await?, count(walls, writer, RepeatColumn::Table).await?))
    }
}


/// The outcome must be a repeat of the refusal `first`.
fn repeated(got: Result<Outcome, Refusal>, first: &Refused, what: &str) -> Result<Repeated, Failure> {
    match got {
        Ok(Outcome::Repeated(done)) if done.first() == first.transaction() && done.cause() == MOVE => Ok(done),
        other => Err(Failure::unrefused(&MOVE, &other).within(&("a repeat of the refusal", first.transaction())).within(what)),
    }
}

#[test]
fn correct_the_same_refusal_again_names_every_unit_as_the_first_and_writes_its_repeat_row_alone() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let writer = &stuck.founded.writer;
        let first = refused(writer.apply(stuck.to_second()?).await, &MOVE, "the move to version 2")?;
        same("the units the first refusal names", &first.blockers(), &stuck.sold)?;
        let (transactions, repeats) = stuck.held().await?;
        same("the repeat rows before the refusal is repeated", &repeats, &0)?;
        let again = repeated(writer.apply(stuck.to_second()?).await, &first, "the move to version 2 again")?;
        same("the units the repeat names", &again.blockers(), &stuck.sold)?;
        same("the suggestions of the repeat", again.suggestions(), first.suggestions())?;
        // The repeat's key is the agent, the operation and the cause, so a move to another version that units break is a repeat too.
        let forward = repeated(writer.apply(stuck.to_third()?).await, &first, "the move to version 3")?;
        same("the units the repeat of a move to a later version names", &forward.blockers(), &stuck.sold)?;
        same("the transactions and the repeat rows after two repeats", &stuck.held().await?, &(transactions, 2))
    })
}

#[test]
fn correct_a_repeat_names_the_units_that_block_the_move_when_it_is_asked() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let writer = &stuck.founded.writer;
        let first = refused(writer.apply(stuck.to_second()?).await, &MOVE, "the move to version 2")?;
        // The second ask carries a data step for one of the two units, so the other alone blocks it: a repeat answers for its own ask,
        // never with the units of the first.
        let [one, two] = stuck.sold.as_slice() else {
            return Err(Failure::unequal("the count of units in sold", &2, &stuck.sold));
        };
        let fixes_one = stuck.to_second()?.changing(Changing::new(*one).stating(stated(stuck.founded.world.attribute, "open")?));
        let partly = repeated(writer.apply(fixes_one).await, &first, "the move that brings one unit to the version")?;
        same("the unit the move left breaking", partly.blockers().as_slice(), std::slice::from_ref(two))
    })
}

/// The retry of `command` must give back the refusal `first`, naming `units`.
async fn retried(writer: &Writer, command: &Command, first: &Refused, units: &[Uuid], what: &str) -> Result<(), Failure> {
    let again = refused(writer.apply(command.clone()).await, &MOVE, what)?;
    same("the transaction, the time and the leaf a retry gives", &(again.transaction(), again.time(), again.leaf()), &(first.transaction(), first.time(), first.leaf()))?;
    same("the units a retry names", again.blockers().as_slice(), units).map_err(|failure| failure.within(what))
}

#[test]
fn deterministic_a_retry_names_every_unit_before_a_restart_and_after_it_and_writes_nothing() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let (asked, repeats) = (stuck.to_second()?, stuck.to_second()?);
        let first = refused(stuck.founded.writer.apply(asked.clone()).await, &MOVE, "the move to version 2")?;
        let repeat = repeated(stuck.founded.writer.apply(repeats.clone()).await, &first, "the move again")?;
        let before = stuck.held().await?;
        retried(&stuck.founded.writer, &asked, &first, &stuck.sold, "a retry of the first refusal").await?;
        same("a retry of the repeat", &repeated(stuck.founded.writer.apply(repeats.clone()).await, &first, "a retry of the repeat")?, &repeat)?;
        same("the transactions and the repeat rows after two retries", &stuck.held().await?, &before)?;
        let Stuck { lane, founded, later: _, sold } = stuck;
        let header = recorded(&lane.walls, &founded.writer).await?;
        let _unheard = founded.writer.close().await?;
        let walls = connect(&lane.url, 16, lane.keys.clone()).await?;
        let reopened = walls.open(&header, Clock::System).await?;
        retried(&reopened, &asked, &first, &sold, "a retry of the first refusal after a restart").await?;
        same("a retry of the repeat after a restart", &repeated(reopened.apply(repeats).await, &first, "a retry of the repeat after a restart")?, &repeat)
    })
}

#[test]
fn correct_a_retry_after_the_wall_took_the_version_gives_the_recorded_refusal_and_names_its_units() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let (world, writer) = (&stuck.founded.world, &stuck.founded.writer);
        let asked = stuck.to_second()?;
        let first = refused(writer.apply(asked.clone()).await, &MOVE, "the move to version 2")?;
        for unit in &stuck.sold {
            ok(writer.apply(stepping(world, *unit, "open")?).await, "a listing is open again")?;
        }
        retried(writer, &asked, &first, &stuck.sold, "a retry once no unit breaks the version").await?;
        ok(writer.apply(stuck.to_second()?).await, "the move once no unit breaks the version")?;
        retried(writer, &asked, &first, &stuck.sold, "a retry once the wall holds the version").await
    })
}
