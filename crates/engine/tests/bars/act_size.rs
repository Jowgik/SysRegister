//! Load (bar 14), one act alone: the latency of one act of N paths, of N facts, of N memberships and of N starts with no fact,
//! for growing N, each on an
//! idle wall of its own, so the size at which one act alone reaches R15's p99 of 50 ms (founder-rulings.md#cell-and-scale) is
//! read, not guessed: the ceiling of Decided 2026-11-15d (1) is set below it. It measures and prints; it asserts no floor, so
//! it is skipped by the workspace run as the load test is. Run it in release, on an idle box:
//! `cargo test --release -p engine --test bars load_one_act_alone -- --nocapture`. Each size is applied `REPEATS` times on its
//! wall and the slowest is printed beside each one: the slowest of a few stands for the p99 of one act of that size alone.
//! An act a ceiling refuses is printed with its code, so the same run after the ceiling shows where it stands.

use crate::common::{Failure, Mounting as _, Lane, World, ok, lane_of, run};
use engine::command::{Changing, Command, Starting};
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use node::link::Beginning;
use std::time::{Duration, Instant};

/// The sizes of one act measured, small to large, fine where the 50 ms is expected to be crossed.
const SIZES: [usize; 11] = [1, 10, 20, 50, 100, 200, 500, 1_000, 2_000, 5_000, 10_000];
/// How many acts of each size are applied on its wall.
const REPEATS: usize = 5;
/// The starts of one setup act: setup stays far below any ceiling the measurement sets.
const SETUP_CHUNK: usize = 20;

/// The four kinds of a change the ceiling counts.
#[derive(Debug, Clone)]
pub(crate) enum Kind {
    Paths,
    Facts,
    Memberships,
    /// Units begun with no fact, so no other ceiling counts them (Decided 2026-11-15e, 2).
    Starts,
}

/// What one act came to, as the record prints it.
fn came_to(got: Result<Outcome, engine::refusal::Refusal>) -> Result<String, Failure> {
    match got {
        Ok(Outcome::Applied(_done)) => Ok(String::from("applied")),
        Ok(Outcome::Refused(done)) => Ok(format!("refused {}", done.cause().code())),
        Ok(Outcome::Repeated(done)) => Ok(format!("repeated {}", done.cause().code())),
        Ok(Outcome::Unproven(refusal)) => Err(Failure::from(refusal).within("an act's trigger was not proven")),
        Err(refusal) => Err(Failure::from(refusal).within("the engine failed")),
    }
}

/// `count` units started on `writer`, each with one fact, a few to an act.
pub(crate) async fn started(world: &World, writer: &Writer, count: usize) -> Result<Vec<Starting>, Failure> {
    let mut units: Vec<Starting> = Vec::with_capacity(count);
    while units.len() < count {
        let mut command: Command = world.command("setup starts", Vec::new())?;
        let chunk = SETUP_CHUNK.min(count.checked_sub(units.len()).ok_or(Failure::overflow("the count of units left to start"))?);
        for _n in 0..chunk {
            let starting = world.valued_starting(World::sides(true, true))?;
            command = command.starting(starting.clone());
            units.push(starting);
        }
        ok(writer.apply(command).await, "a setup act")?;
    }
    Ok(units)
}

/// The `repeat`th act of `kind` and `size` on the wall: its command, made before the clock starts.
pub(crate) fn act(world: &World, kind: &Kind, units: &[Starting], node: Option<&Beginning>, repeat: usize) -> Result<Command, Failure> {
    let mut command: Command = match kind {
        Kind::Paths => {
            let treasury = world.treasury()?;
            let moves = units.iter().map(|unit| world.path(1, treasury, unit.unit())).collect::<Result<Vec<_>, Failure>>()?;
            world.command("one act of paths", moves)?
        }
        Kind::Facts | Kind::Memberships => world.command("one act of facts or memberships", Vec::new())?,
        Kind::Starts => world.command("one act of starts", Vec::new())?,
    };
    for unit in units {
        command = match (kind, node) {
            (Kind::Paths, _node) => command,
            (Kind::Facts, _node) => command.changing(Changing::new(unit.unit()).stating(world.fact(&format!("name {repeat}"))?)),
            (Kind::Memberships, Some(at)) if repeat.is_multiple_of(2) => command.joining(unit, at),
            (Kind::Memberships, Some(at)) => command.leaving(unit, at),
            (Kind::Memberships, None) => return Err(Failure::missing("node of a membership act", &repeat)),
            (Kind::Starts, _node) => command.starting(world.valued_start(World::sides(true, true))?.stating(world.active()?)),
        };
    }
    Ok(command)
}

/// A wall of its own on `lane`, founded, booted, with its treasury and `size` units started, and for `Kind::Memberships` a node
/// begun by one more unit, so every one of the `size` can join it.
pub(crate) async fn wall_for(lane: &Lane, kind: Kind, size: usize) -> Result<(World, Writer, Vec<Starting>, Option<Beginning>), Failure> {
    let mut world = World::mounting().with_nodes();
    let writer = lane.found(&mut world, Clock::System).await?;
    world.boot(&writer).await?;
    ok(writer.apply(world.opens_treasury()?).await, "the treasury")?;
    let units = started(&world, &writer, size).await?;
    let node = match kind {
        Kind::Memberships => {
            let first = started(&world, &writer, 1).await?;
            let first = first.first().ok_or_else(|| Failure::missing("first member of the node", "the units started"))?;
            let begins = world.command("a node begun", Vec::new())?;
            let node = Beginning::by(world.wall, begins.transaction(), 0, first, crate::common::node_under()?)?.stating(crate::common::node_open()?);
            ok(writer.apply(begins.beginning(node.clone())).await, "the node")?;
            Some(node)
        }
        Kind::Paths | Kind::Facts | Kind::Starts => None,
    };
    Ok((world, writer, units, node))
}

#[test]
fn load_one_act_alone_by_its_paths_facts_memberships_and_starts() -> Result<(), Failure> {
    run(async {
        let lane = lane_of(24).await?;
        for kind in [Kind::Paths, Kind::Facts, Kind::Memberships, Kind::Starts] {
            for size in SIZES {
                let (world, writer, units, node) = wall_for(&lane, kind.clone(), size).await?;
                let mut slowest = Duration::ZERO;
                let mut each: Vec<String> = Vec::with_capacity(REPEATS);
                for repeat in 0..REPEATS {
                    let command = act(&world, &kind, &units, node.as_ref(), repeat)?;
                    let began = Instant::now();
                    let got = writer.apply(command).await;
                    let took = began.elapsed();
                    each.push(format!("{} {}", took.as_micros(), came_to(got)?));
                    slowest = slowest.max(took);
                }
                support::say!("act_size: kind {kind:?} n {size} slowest_us {} each_us [{}]", slowest.as_micros(), each.join(", "));
            }
        }
        Ok(())
    })
}
