//! Defect 9a, ADR 0010: the measurement the founder ordered before a rule over a node's members is designed (founder, 2026-11-29: "a
//! load run on a node with many members, the read cost at each join, leave and move, with their record"; design.md 4.3). One wall,
//! one node kind with count rules (design.md section 3: "They are checked on every join, leave and state move, and a rule may read
//! the member's own state"), one node grown to 1,000, 10,000 and 100,000 members in acts under the act ceiling (design.md section 6;
//! `transaction::ceiling`). At each size a fresh member joins the node, moves its state and leaves, three rounds, each act timed; the
//! same three acts run on a node of one member in the same wall, the control. The count rules read a node's members from the writer's
//! memory by the node's key (`crates/engine/src/kind_rules/act_plan.rs`, `members_of` and `node_now`), never from the database, so the
//! read's cost is the act's time on the big node over the control's. Every figure is printed with the node's member count on its line;
//! the run's log is its record (scripts/box/lanebox.sh, mode load). At the largest size the whole wall is audited once (`restore`) and
//! replayed once on a fresh database (`Record::check`, design.md section 9), each timed, for the bounds of the engine's calls; a unit
//! held out or a finding fails the check. Bar 14, load, in release on the box (scripts/box/load.env). No assert macro (clippy.toml):
//! the check returns `Result<(), Failure>` (`support::failure`).

use base::fact::FactValue;
use base::id::Uuid;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::recorded::Record;
use engine::writer::Writer;
use fixture::carry::{Carrier as _, Project as _};
use fixture::lane::{found, lane};
use fixture::outcome::{ok, run};
use fixture::world::World;
use node::fact::Ask;
use node::link::Beginning;
use record::fact::Stance;
use record::start::Under;
use std::time::Instant;
use support::failure::{Failure, none};
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity, Stateful as _};
use unit::shelf::Version;

/// The name of the node kind.
const GROUP: &str = "group";
/// The name of the member kind.
const MEMBER: &str = "member";
/// The member counts the node is measured at.
const SIZES: [usize; 3] = [1_000, 10_000, 100_000];
/// The rounds at each size (ADR 0010: "Three runs each point, medians quoted").
const ROUNDS: usize = 3;
/// The most members of a state a node holds: over the largest size and its rounds, so every measured act applies.
const HELD: usize = 200_000;
/// The most nodes a member is in: one, the node it joins.
const IN: usize = 1;

/// The member kind: states `a` and `b`, each reached from the other, its state its only fact.
fn member_kind(state: Uuid) -> Result<Entity, Failure> {
    Ok(Entity::new(state, "a", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|body| body.then("a", "b")).and_then(|body| body.then("b", "a"))?)
}

/// The node kind: one node state, `open`, and the count rules of both member states: an open node holds at most `HELD` members of
/// each, and a member is in at most `IN` open node.
fn node_kind(state: Uuid) -> Result<Membership, Failure> {
    Ok(Membership::stating(state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a", "b"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "a", Count::at_most(HELD), Count::at_most(IN)))
        .and_then(|stating| stating.rule("open", "b", Count::at_most(HELD), Count::at_most(IN)))
        .and_then(unit::membership::Stating::declared)?)
}

/// The wall's world, its writer, and the versions of the member kind and the node kind it moved to.
struct Scene {
    world: World,
    writer: Writer,
    member: Version<Entity>,
}

impl Scene {
    /// A member in state `a`, not yet started.
    fn member(&self) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&self.member)?.stating(FactAsk::new(self.world.attribute, FactValue::text("a")?, Stance::Assert)))
    }

    /// `members` new members, started in acts of at most `each` starts, applied.
    async fn started(&self, members: usize, each: usize) -> Result<Vec<Starting>, Failure> {
        let mut held = Vec::with_capacity(members);
        while held.len() < members {
            let mut command = self.world.command("starts members", Vec::new())?;
            let mut batch = 0_usize;
            while batch < each && held.len() < members {
                let member = self.member()?;
                command = command.starting(member.clone());
                held.push(member);
                batch = batch.checked_add(1).ok_or_else(|| Failure::overflow("the count of a batch"))?;
            }
            ok(self.writer.apply(command).await, "an act of starts")?;
        }
        Ok(held)
    }

    /// The node begun by `members` in its state `open`, applied.
    async fn begun(&self, members: &[Starting]) -> Result<Beginning, Failure> {
        let command = self.world.command("begins a node", Vec::new())?;
        let (first, others) = members.split_first().ok_or_else(|| Failure::missing("first member, which begins a node", members))?;
        let mut node = Beginning::by(self.writer.wall(), command.transaction(), 0, first, Under::of(GROUP, 1)?)?;
        for other in others {
            node = node.with(other);
        }
        node = node.stating(Ask::Fact { attribute: self.world.attribute, value: FactValue::text("open")? });
        ok(self.writer.apply(command.beginning(node.clone())).await, "a node begins")?;
        Ok(node)
    }

    /// `members` join `node`, in acts of at most `each` joins, applied.
    async fn joined(&self, members: &[Starting], node: &Beginning, each: usize) -> Result<(), Failure> {
        for batch in members.chunks(each) {
            let mut command = self.world.command("joins a node", Vec::new())?;
            for member in batch {
                command = command.joining(member, node);
            }
            ok(self.writer.apply(command).await, "an act of joins")?;
        }
        Ok(())
    }

    /// The microseconds the writer takes to apply `command`, which must apply.
    async fn timed(&self, command: Command, what: &str) -> Result<u128, Failure> {
        let began = Instant::now();
        let got = self.writer.apply(command).await;
        let micros = began.elapsed().as_micros();
        ok(got, what)?;
        Ok(micros)
    }

    /// One round on `node`: a started member joins it, moves to state `b` and leaves; the microseconds of each act.
    async fn round(&self, node: &Beginning) -> Result<Acts, Failure> {
        let member = self.started(1, 1).await?.pop().ok_or_else(|| Failure::missing("member", "the one member started"))?;
        let join = self.timed(self.world.command("joins a node", Vec::new())?.joining(&member, node), "a join").await?;
        let moved = Changing::new(member.unit()).stating(FactAsk::new(self.world.attribute, FactValue::text("b")?, Stance::Assert));
        let moving = self.timed(self.world.command("moves a member", Vec::new())?.changing(moved), "a member's state move").await?;
        let leave = self.timed(self.world.command("leaves a node", Vec::new())?.leaving(&member, node), "a leave").await?;
        Ok(Acts { join, moving, leave })
    }
}

/// The microseconds of one round's three acts.
#[derive(Debug, Clone)]
struct Acts {
    join: u128,
    moving: u128,
    leave: u128,
}

/// The median of `rounds` by `pick`.
fn median(rounds: &[Acts], pick: fn(&Acts) -> u128) -> Result<u128, Failure> {
    let mut each: Vec<u128> = rounds.iter().map(pick).collect();
    each.sort_unstable();
    let middle = each.len().checked_div(2).ok_or_else(|| Failure::overflow("the place of the median"))?;
    each.get(middle).copied().ok_or_else(|| Failure::missing("round at the median", &each))
}

/// `big` over `control`, signed: the count rules' read of the node's members.
fn over(big: u128, control: u128) -> Result<i128, Failure> {
    i128::try_from(big)?.checked_sub(i128::try_from(control)?).ok_or_else(|| Failure::overflow("the big node's time less the control's"))
}

#[test]
fn load_a_join_a_leave_and_a_state_move_as_one_node_holds_a_thousand_ten_thousand_and_a_hundred_thousand_members() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let (world, writer) = (wall.world, wall.writer);
        let project = *wall.project.ok_or_else(|| Failure::missing("project whose kinds the wall moves to", &world.wall))?;
        let member = world.version_of(MEMBER, member_kind(world.attribute)?)?;
        let group = world.version_of(GROUP, node_kind(world.attribute)?)?;
        ok(writer.apply(world.carrying(&lane.walls, &project, &member).await?).await, "the wall moves to the member kind")?;
        ok(writer.apply(world.carrying(&lane.walls, &project, &group).await?).await, "the wall moves to the node kind")?;
        let scene = Scene { world, writer, member };
        // The act ceiling (design.md section 6): a member's start states one fact, its state, so an act of starts holds the fewer of
        // the starts and the facts ceilings, and an act of joins the memberships ceiling.
        let starts_each = transaction::ceiling::STARTS.min(transaction::ceiling::FACTS);
        let joins_each = transaction::ceiling::MEMBERSHIPS;
        let control = scene.begun(&scene.started(1, 1).await?).await?;
        let first = scene.started(joins_each, starts_each).await?;
        let node = scene.begun(&first).await?;
        let mut members = first.len();
        for size in SIZES {
            let grown = Instant::now();
            let added = size.checked_sub(members).ok_or_else(|| Failure::unequal("the members the node holds, at most", &size, &members))?;
            let mut left = added;
            while left > 0 {
                let batch = left.min(joins_each);
                let joining = scene.started(batch, starts_each).await?;
                scene.joined(&joining, &node, joins_each).await?;
                left = left.checked_sub(batch).ok_or_else(|| Failure::overflow("the members left to join"))?;
            }
            members = size;
            support::say!("load figures, the node grown to {members} members by {added} starts in acts of at most {starts_each} and {added} joins in acts of at most {joins_each} (members, milliseconds): ({members}, {})", grown.elapsed().as_millis());
            let (mut big, mut small) = (Vec::with_capacity(ROUNDS), Vec::with_capacity(ROUNDS));
            for _round in 0..ROUNDS {
                big.push(scene.round(&node).await?);
                small.push(scene.round(&control).await?);
            }
            let (join, moving, leave) = (median(&big, |acts| acts.join)?, median(&big, |acts| acts.moving)?, median(&big, |acts| acts.leave)?);
            let (control_join, control_moving, control_leave) = (median(&small, |acts| acts.join)?, median(&small, |acts| acts.moving)?, median(&small, |acts| acts.leave)?);
            support::say!(
                "load figures, a join, a member's state move and a leave on one node under its count rules, medians of {ROUNDS} rounds (members, join us, move us, leave us): ({members}, {join}, {moving}, {leave}); the node of one member (join us, move us, leave us): ({control_join}, {control_moving}, {control_leave}); the count rules' read of {members} members over it (join us, move us, leave us): ({}, {}, {}); rounds {big:?}; control rounds {small:?}",
                over(join, control_join)?,
                over(moving, control_moving)?,
                over(leave, control_leave)?,
            );
        }
        let began = Instant::now();
        let held_out = scene.writer.restore().await?;
        support::say!("load audit: the wall of {members} members audited and its memory read again (restore) in {} ms, held out {}", began.elapsed().as_millis(), held_out.len());
        none("the units an honest wall's audit held out", &held_out)?;
        let began = Instant::now();
        let record = Record::read(&lane.walls, &scene.writer).await?;
        let reading = began.elapsed();
        let again = lane.sharing().await?;
        let began = Instant::now();
        let findings = record.check(&again.walls).await?;
        support::say!(
            "load replay: the {} acts of the wall of {members} members read in {} ms and run again on a fresh database in {} ms, findings {}",
            record.acts().len(),
            reading.as_millis(),
            began.elapsed().as_millis(),
            findings.len()
        );
        none("the differences of the replay from the record", &findings)
    })
}
