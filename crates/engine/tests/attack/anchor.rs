//! Door 2, the store rewritten or rolled back (design.md section 7, E5, "heads signed by a separate sealer and anchored
//! outside"; section 11, "Store rolled back | Detected against the anchored head"; core-rules.md, bar 1 and bar 2). The attacker
//! here has the power the design grants a customer-hosted database: he can replace the whole store with another one the engine
//! itself wrote. A second database is given the first one's commands by replay, which reproduces every row and every block
//! (bar 2), cut short, altered or extended; the wall on it is then verified against the heads the sealer signed for the first.
//! Each attack has its good case beside it: the whole, unaltered replay is clean against the same heads.

use crate::common::{Mounting as _, Lane, World, founded, recorded, run, shown};
use base::id::Uuid;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::{Clock, Writer};
use seal::head::HeadSource;
use seal::refusal::Refusal as SealRefusal;
use sealer::signing::{Outcome as Sealed, Sealer};
use sealer::store::MemoryHeads;
use transaction::Header;
use seal::verify::Finding;

/// How many commits the sealer signed before the history went on: the founding act and seven commands.
const SIGNED: usize = 8;

/// A wall's recorded history: its commands, what the engine answered, the sealer's heads for the first `SIGNED` of them.
struct History {
    world: World,
    commands: Vec<Command>,
    unit_b: Uuid,
    outcomes: Vec<Outcome>,
    header: Header<engine::cause::Cause, base::mark::Read>,
    sealer: Sealer,
    heads: MemoryHeads,
}

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [11_u8; 32])
}

/// The commands: the declaration, two starts, changes, a transfer, a refusal, and `extra` more changes after them; and the id
/// of the unit b.
async fn commands(world: &World, extra: usize) -> Result<(Vec<Command>, Uuid), String> {
    let (a, b) = (world.valued_starting(World::sides(false, true))?, world.valued_starting(World::sides(true, true))?);
    let transfer = vec![world.path(5, a.unit(), b.unit())?];
    let mut list: Vec<Command> = vec![world.bootstrap()?.into()];
    list.extend(world.moves_to_valued_kinds().await?);
    list.push(world.opens_treasury()?);
    list.push(world.command("start a and b", Vec::new())?.starting(a.clone()).starting(b.clone()));
    list.push(world.change(a.unit(), 100)?);
    list.push(world.change(a.unit(), -30)?);
    list.push(world.command("a transfer", transfer)?);
    list.push(world.change(b.unit(), 7)?);
    list.push(world.change(a.unit(), -10)?);
    list.push(world.change(a.unit(), -1_000)?);
    list.push(world.change(b.unit(), 3)?);
    for _more in 0..extra {
        list.push(world.change(b.unit(), 1)?);
    }
    Ok((list, b.unit()))
}

async fn apply_all(writer: &Writer, list: &[Command]) -> Result<Vec<Outcome>, String> {
    let mut outcomes = Vec::new();
    for command in list {
        outcomes.push(writer.apply(command.clone()).await.map_err(shown)?);
    }
    Ok(outcomes)
}

/// A wall of `SIGNED + extra` commands, the sealer's heads signed after the eighth, and the first database it is on.
async fn history(extra: usize) -> Result<(History, Lane, Writer), String> {
    let mut world = World::mounting().with_nodes();
    let (first, writer) = founded(&mut world, Clock::System).await?;
    let (list, unit_b) = commands(&world, extra).await?;
    let (signed_part, later) = list.split_at(SIGNED.saturating_sub(1));
    let mut outcomes = vec![world.founded()?];
    outcomes.extend(apply_all(&writer, signed_part).await?);
    let sealer = sealer(writer.wall());
    let mut heads = MemoryHeads::signed_by(sealer.key());
    let log = first.walls.stored_chain(&writer).await.map_err(shown)?;
    match sealer.seal_log(log, &mut heads).await.map_err(shown)? {
        Sealed::Signed(count) if count == SIGNED => {}
        Sealed::Signed(count) => return Err(format!("the sealer signed {count} heads for {SIGNED} commits")),
        Sealed::Withheld(report) => return Err(format!("the sealer withheld an intact log: {:?}", report.findings())),
    }
    outcomes.extend(apply_all(&writer, later).await?);
    let header = recorded(&first.walls, &writer).await?;
    Ok((History { world, commands: list, unit_b, outcomes, header, sealer, heads }, first, writer))
}

/// The wall of `history` on a second database, given `list` to apply in the times of the first.
async fn replayed(history: &History, first: &Lane, list: &[Command]) -> Result<(Lane, Writer), String> {
    let second = first.sharing().await?;
    let writer = second.refound(&history.world, &history.header, Clock::Replay(history.outcomes.clone())).await?;
    let _answers = apply_all(&writer, list).await?;
    Ok((second, writer))
}

async fn against_heads(history: &History, on: &Lane, writer: &Writer) -> Result<Vec<Finding<engine::refusal::Refusal>>, String> {
    Ok(on.walls.verify_anchored(writer, &history.heads, &history.sealer.key()).await.map_err(shown)?.findings().to_vec())
}

fn prefix(list: &[Command], length: usize) -> Result<&[Command], String> {
    list.get(..length).ok_or_else(|| String::from("a prefix past the end"))
}

#[test]
fn audited_the_whole_replay_of_a_signed_wall_is_clean_and_an_unsigned_tail_is_no_finding() -> Result<(), String> {
    run(async {
        let (history, first, writer) = history(2).await?;
        let own = first.walls.verify_anchored(&writer, &history.heads, &history.sealer.key()).await.map_err(shown)?;
        if !own.findings().is_empty() {
            return Err(format!("the wall with two commits past its signed head is not clean: {:?}", own.findings()));
        }
        let (second, replay) = replayed(&history, &first, &history.commands).await?;
        let findings = against_heads(&history, &second, &replay).await?;
        if findings.is_empty() { Ok(()) } else { Err(format!("a whole replay on a second database is not clean against the first's heads: {findings:?}")) }
    })
}

#[test]
fn audited_a_store_rolled_back_to_an_earlier_commit_is_named_against_the_signed_head() -> Result<(), String> {
    run(async {
        let (history, first, _writer) = history(0).await?;
        // The commits kept are counted with the founding act, which every wall holds: no store of fewer than one commit opens.
        for kept in [7_usize, 5, 2, 1] {
            let (second, replay) = replayed(&history, &first, prefix(&history.commands, kept.saturating_sub(1))?).await?;
            let findings = against_heads(&history, &second, &replay).await?;
            let from = i64::try_from(kept).map_err(shown)?.checked_add(1).ok_or_else(|| String::from("a count past 64 bits"))?;
            if findings != [Finding::<engine::refusal::Refusal>::TailRemoved { from, to: 8 }] {
                return Err(format!("FAULT: a store rolled back to {kept} commits, heads signed to 8: want TailRemoved {from} to 8, found {findings:?}"));
            }
            // The sealer will not sign the rolled-back log either.
            let mut heads = history.heads.clone();
            let log = second.walls.stored_chain(&replay).await.map_err(shown)?;
            match history.sealer.seal_log(log, &mut heads).await.map_err(shown)? {
                Sealed::Withheld(report) if report.findings() == [seal::verify::Finding::TailRemoved { from, to: 8 }] => {}
                other @ (Sealed::Signed(_) | Sealed::Withheld(_)) => return Err(format!("FAULT: the sealer did not withhold a log rolled back to {kept} commits: {other:?}")),
            }
        }
        Ok(())
    })
}

#[test]
fn audited_a_history_rewritten_from_a_middle_commit_is_named_against_the_signed_head_whatever_its_length() -> Result<(), String> {
    run(async {
        // The second database holds a different, internally whole history: the same commands but for the fifth, which moves
        // another amount. The first eight blocks are signed; the second database has eight, nine or ten of its own.
        let (history, first, _writer) = history(2).await?;
        let mut forged = history.commands.clone();
        *forged.get_mut(3).ok_or_else(|| String::from("no fifth commit"))? = history.world.change(history.unit_b, 9)?;
        for length in [8_usize, 9, 10] {
            let (second, replay) = replayed(&history, &first, prefix(&forged, length.saturating_sub(1))?).await?;
            let findings = against_heads(&history, &second, &replay).await?;
            if findings.is_empty() {
                return Err(format!("FAULT: a history rewritten from its fifth commit and {length} commits long verifies clean against heads signed to 8"));
            }
            if !findings.contains(&Finding::<engine::refusal::Refusal>::BlockChanged { sequence: 8 }) {
                return Err(format!("a history rewritten from its fifth commit, {length} commits long: block 8 is not named: {findings:?}"));
            }
        }
        Ok(())
    })
}

/// A head store that answers every wall with the heads of one other wall.
#[derive(Debug)]
struct Relabelled {
    heads: MemoryHeads,
    of: Uuid,
}

impl HeadSource for Relabelled {
    fn latest(&self, _wall: Uuid) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        self.heads.latest(self.of)
    }

    fn at(&self, _wall: Uuid, number: i64) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        self.heads.at(self.of, number)
    }
}

#[test]
fn audited_a_head_of_another_wall_is_refused_and_never_read_as_this_walls() -> Result<(), String> {
    run(async {
        let (one, _lane_one, _writer_one) = history(0).await?;
        let (_two, lane_two, writer_two) = history(0).await?;
        let relabelled = Relabelled { heads: one.heads.clone(), of: one.world.wall };
        match lane_two.walls.verify_anchored(&writer_two, &relabelled, &one.sealer.key()).await {
            Err(Refusal::Seal(SealRefusal::OfAnotherWall)) => Ok(()),
            Err(other) => Err(format!("a head of another wall was refused as {other:?}, not OfAnotherWall")),
            Ok(report) => Err(format!("FAULT: a head of another wall was taken: {:?}", report.findings())),
        }
    })
}
