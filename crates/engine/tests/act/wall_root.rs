//! The wall's root fed by the writer and checked by the verifier (docs/design.md, 4.6: "persists the changed path once per batch";
//! section 6, step 8; section 3: a sequence per (node, member), the node's place and count after). Each tampering is named beside
//! its clean case, and a replay on a second database gives the same root, in another order another one (core-rules.md, bar 2).
//! The acts of one batch share one root and one path (section 8: "One level-tree update and one root per batch").

use std::sync::Arc;
use crate::common::{ActWorld, Founded, Lane, World, applied, found, grant_node, lane, lane_of, lane_under, ok, queued, rows, run};
use crate::split::acts_of;
use support::failure::Failure;
use base::id::Uuid;
use node::change::Change;
use store::node::change::Column as MembershipColumn;
use action::operation::Operation;
use record::state::VersionRow;
use store::record::state::VersionColumn;
use store::stored::Cell;
use engine::bind::Param;
use engine::command::{Changing, Command, Starting};
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::sealing::{BlockColumn, BlockRow, Sealed};
use engine::wall_path::{PathColumn, PathRow};
use engine::writer::{Clock, Writer};
use seal::publish::Publication;
use seal::verify::Run;
use seal::table::Table;
use seal::wall_root::{Batch, Changed, WallRoot};
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::collections::{BTreeMap, BTreeSet};
use transaction::Header;
use seal::verify::Finding;
pub(crate) use fixture::shared::{id_is};

const ALL: [Operation; 5] = [Operation::Declare, Operation::Start, Operation::State, Operation::Join, Operation::Leave];


/// The root of a tree made new over the units' current hashes, as the units' own rows give them: the last version of each.
async fn recomputed_root(lane: &Lane, writer: &Writer) -> Result<[u8; 32], Failure> {
    let versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, writer, VersionColumn::Table).await?;
    let mut last: BTreeMap<Uuid, (i64, [u8; 32])> = BTreeMap::new();
    for row in &versions {
        let newer = last.get(&row.unit()).is_none_or(|(number, _leaf)| *number < row.version());
        if newer {
            let _earlier = last.insert(row.unit(), (row.version(), row.leaf()));
        }
    }
    let mut tree = WallRoot::new()?;
    let mut changed = last.into_iter().map(|(unit, (_number, leaf))| Changed::new(unit, leaf));
    if let Some(first) = changed.next() {
        let mut batch = Batch::of(first);
        for next in changed {
            batch = batch.and(next)?;
        }
        let _applied = tree.apply(&batch)?;
    }
    Ok(tree.root())
}

/// The root the writer stored in the transaction `tx`.
async fn stored_root(lane: &Lane, writer: &Writer, tx: Uuid) -> Result<[u8; 32], Failure> {
    let path: Vec<PathRow<base::mark::Read>> = rows(&lane.walls, writer, PathColumn::Table).await?;
    // The root is the node at the highest level the transaction stored (Decided 2026-11-14a: the tree holds a node only
    // where its units' paths branch, so the root stands at the level where its ids first part).
    let own: Vec<(i64, u128, [u8; 32])> = path.iter().filter(|row| row.tx() == tx).map(PathRow::node).collect();
    let top = own.iter().map(|node| node.0).max();
    let root: Vec<[u8; 32]> = own.iter().filter(|node| Some(node.0) == top).map(|node| node.2).collect();
    match root.as_slice() {
        [only] => Ok(*only),
        other => Err(Failure::unequal("the root nodes the transaction stored", &1_i32, other)),
    }
}

/// The transaction of the act a block seals: every block here seals an act.
fn act_of(block: &BlockRow<base::mark::Read>) -> Result<Uuid, Failure> {
    match block.sealed() {
        Sealed::Act(tx) => Ok(tx),
        Sealed::Repeat(trigger) => Err(Failure::unequal("what the block seals", &"an act", &Sealed::Repeat(trigger)).within(&block.sequence())),
    }
}

/// A wall of one declared fact whose acts the tests send.
struct Scene {
    lane: Lane,
    writer: Writer,
    world: World,
}

async fn scene() -> Result<Scene, Failure> {
    let world = World::new();
    let lane = lane().await?;
    let wall = found(&lane, world, &ALL).await?;
    ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
    Ok(Scene { lane, writer: wall.writer, world: wall.world })
}

impl Scene {
    /// An act that starts `units` units: the transaction it made.
    async fn starts(&self, units: usize) -> Result<(Uuid, Vec<Starting>), Failure> {
        let mut command = self.world.command("start", Vec::new())?;
        let mut started = Vec::new();
        for _n in 0..units {
            let unit = self.world.starting()?;
            command = command.starting(unit.clone());
            started.push(unit);
        }
        Ok((applied(self.writer.apply(command).await, "a start")?.transaction(), started))
    }

    /// An act that states one more fact of `unit`.
    async fn changes(&self, unit: &Starting, name: &str) -> Result<Uuid, Failure> {
        let command = self.world.command("change", Vec::new())?.changing(Changing::new(unit.unit()).stating(self.world.fact(name)?));
        Ok(applied(self.writer.apply(command).await, "a change")?.transaction())
    }

    /// What verifying finds.
    async fn report(&self) -> Result<Vec<Finding<engine::refusal::Refusal>>, Failure> {
        Ok(self.lane.walls.verify(&self.writer, &Publication::Nothing).await?.findings().to_vec())
    }

    /// The number of the commit that sealed `tx`.
    async fn commit_of(&self, tx: Uuid) -> Result<i64, Failure> {
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&self.lane.walls, &self.writer, BlockColumn::Table).await?;
        blocks.iter().find(|block| block.sealed() == Sealed::Act(tx)).map(BlockRow::sequence).ok_or_else(|| Failure::missing("block that seals this transaction", &tx))
    }
}

#[test]
fn correct_the_wall_root_after_each_batch_is_the_root_over_the_units_current_hashes() -> Result<(), Failure> {
    run(async {
        let scene = scene().await?;
        let (first, units) = scene.starts(3).await?;
        let (stored, over) = (stored_root(&scene.lane, &scene.writer, first).await?, recomputed_root(&scene.lane, &scene.writer).await?);
        if stored != over {
            return Err(Failure::unequal("the stored root after three starts, the one over the units' hashes", &over, &stored));
        }
        let (second, _more) = scene.starts(2).await?;
        let after_start = stored_root(&scene.lane, &scene.writer, second).await?;
        if after_start != recomputed_root(&scene.lane, &scene.writer).await? {
            return Err(Failure::unequal("the stored root after two more starts", &"the root over the units' hashes", &after_start));
        }
        let third = scene.changes(units.first().ok_or_else(|| Failure::missing("unit started", &units))?, "renamed").await?;
        let after_change = stored_root(&scene.lane, &scene.writer, third).await?;
        if after_change != recomputed_root(&scene.lane, &scene.writer).await? {
            return Err(Failure::unequal("the stored root after a change", &"the root over the units' last hashes", &after_change));
        }
        if after_start == after_change || stored_root(&scene.lane, &scene.writer, first).await? == after_start {
            return Err(Failure::unequal("the root after a batch that changed a unit", &"another root", &(after_start, after_change)));
        }
        // The path of the act that changed one unit is that unit's leaf (level 0) and each node above it (Decided 2026-11-14a:
        // a node stands only where the units' paths branch): one branch at each level where another unit's id first parts
        // from the changed one's, one above their highest differing bit, counted from the ids alone.
        let changed = units.first().ok_or_else(|| Failure::missing("unit started", &units))?.unit().as_u128();
        let versions: Vec<VersionRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, VersionColumn::Table).await?;
        let mut expected: BTreeSet<i64> = BTreeSet::from([0]);
        for other in versions.iter().map(|row| row.unit().as_u128()).filter(|other| *other != changed) {
            let level = u128::BITS.checked_sub((changed ^ other).leading_zeros()).ok_or_else(|| Failure::overflow("the level where two units part"))?;
            let _new = expected.insert(i64::from(level));
        }
        let path: Vec<PathRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, PathColumn::Table).await?;
        let mut own: Vec<i64> = path.iter().filter(|row| row.tx() == third).map(|row| row.node().0).collect();
        own.sort_unstable();
        let expected: Vec<i64> = expected.into_iter().collect();
        if own != expected {
            return Err(Failure::unequal("the levels of the nodes one changed unit persisted", &expected, &own));
        }
        let found = scene.report().await?;
        if !found.is_empty() {
            return Err(Failure::standing("the findings of a clean wall", &found));
        }
        Ok(())
    })
}

#[test]
fn sealed_the_acts_of_one_batch_are_sealed_under_its_one_root_and_its_path_is_stored_once() -> Result<(), Failure> {
    run(async {
        let scene = scene().await?;
        // 2,000 starts, as acts within the ceilings of one act (Decided 2026-11-15e, 1), keep the writer busy while the starts
        // after them wait in its channel: they are decided as one batch.
        let mut sizes = acts_of(2_000)?;
        sizes.extend([1, 1, 1, 1, 1, 1]);
        let made = queued(&scene.world, &scene.writer, &sizes).await?;
        let mut blocks: Vec<BlockRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        blocks.sort_by_key(BlockRow::sequence);
        let path: Vec<PathRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, PathColumn::Table).await?;
        let queued_blocks: Vec<&BlockRow<base::mark::Read>> = blocks.iter().filter(|block| matches!(block.sealed(), Sealed::Act(tx) if made.contains(&tx))).collect();
        if queued_blocks.len() != made.len() {
            return Err(Failure::unequal("the blocks of the queued acts, one each", &made.len(), &queued_blocks.len()));
        }
        let runs: Vec<&[&BlockRow<base::mark::Read>]> = queued_blocks.chunk_by(|earlier, later| earlier.wall_root() == later.wall_root()).collect();
        if runs.iter().all(|run| run.len() < 2) {
            return Err(Failure::missing("batch of two queued acts or more", &runs.len()));
        }
        for run in runs {
            // Every act of the run made a version, so the path is stored under its last act, and under no other.
            let txs: BTreeSet<Uuid> = run.iter().map(|block| act_of(block)).collect::<Result<_, _>>()?;
            let last = act_of(run.last().ok_or_else(|| Failure::missing("last block of the run", run))?)?;
            let holding: BTreeSet<Uuid> = path.iter().map(PathRow::tx).filter(|tx| txs.contains(tx)).collect();
            if holding != BTreeSet::from([last]) {
                return Err(Failure::unequal("the acts a batch stored its path under, its last alone", &last, &holding).within(&run.len()));
            }
            let root = stored_root(&scene.lane, &scene.writer, last).await?;
            if run.iter().any(|block| block.wall_root() != root) {
                return Err(Failure::unequal("the root every block of the batch holds, the one its path stored", &root, run));
            }
        }
        let last = *made.last().ok_or_else(|| Failure::missing("queued act", &made))?;
        let (stored, over) = (stored_root(&scene.lane, &scene.writer, last).await?, recomputed_root(&scene.lane, &scene.writer).await?);
        if stored != over {
            return Err(Failure::unequal("the stored root after the batches, the one over the units' hashes", &over, &stored));
        }
        exactly("the batched wall", &scene.report().await?, Vec::new())?;
        // The record recovers to the same paths, and a re-run on a second database seals the batch's acts under the same roots.
        let record = Record::read(&scene.lane.walls, &scene.writer).await?;
        let (_recovery, recovered) = record.recover()?;
        if !recovered.is_empty() {
            return Err(Failure::standing("what recovery of the batched wall found", &recovered));
        }
        let second = lane_under(8, Arc::clone(&scene.lane.keys)).await?;
        let rerun = record.check(&second.walls).await?;
        if rerun.is_empty() { Ok(()) } else { Err(Failure::standing("what a re-run of the batched wall found", &rerun)) }
    })
}

/// A superuser outside the engine.
struct Tamper {
    pool: PgPool,
}

impl Tamper {
    async fn of(url: &str) -> Result<Self, Failure> {
        Ok(Self { pool: PgPoolOptions::new().max_connections(2).connect(url).await? })
    }

    async fn send(&self, sql: String, values: Vec<sea_query::Value>) -> Result<(), Failure> {
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&self.pool).await?;
        if done.rows_affected() == 0 { Err(Failure::missing("row the tampering touched", &sql)) } else { Ok(()) }
    }
}

fn exactly(what: &str, found: &[Finding<engine::refusal::Refusal>], want: Vec<Finding<engine::refusal::Refusal>>) -> Result<(), Failure> {
    let (found, want): (BTreeSet<Finding<engine::refusal::Refusal>>, BTreeSet<Finding<engine::refusal::Refusal>>) = (found.iter().cloned().collect(), want.into_iter().collect());
    if found == want { Ok(()) } else { Err(Failure::unequal("the findings, exactly", &want, &found).within(what)) }
}

#[test]
fn sealed_a_changed_path_row_is_named_with_its_commit_beside_the_clean_wall() -> Result<(), Failure> {
    run(async {
        let scene = scene().await?;
        let (_first, units) = scene.starts(3).await?;
        let second = scene.changes(units.first().ok_or_else(|| Failure::missing("unit started", &units))?, "renamed").await?;
        let (third, _more) = scene.starts(1).await?;
        exactly("the clean wall", &scene.report().await?, Vec::new())?;
        let stored: Vec<PathRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, PathColumn::Table).await?;
        let root_level = stored.iter().filter(|row| row.tx() == second).map(|row| row.node().0).max().ok_or_else(|| Failure::missing("path the act stored", &second))?;
        let (statement, values) = Query::update()
            .table(PathColumn::Table)
            .value(PathColumn::Hash, Expr::val(Cell::Leaf([9_u8; 32]).value()))
            .and_where(Expr::col(PathColumn::Tx).eq(id_is(second)))
            .and_where(Expr::col(PathColumn::Level).eq(Expr::val(Cell::Int(root_level).value())))
            .build(PostgresQueryBuilder);
        Tamper::of(&scene.lane.url).await?.send(statement, values.0).await?;
        exactly("a changed root node", &scene.report().await?, vec![Finding::<engine::refusal::Refusal>::WallPathChanged { commit: scene.commit_of(second).await? }])?;
        // A later act is held to the units' hashes, not to the changed row: only the commit of the row is named.
        let (earlier, later) = (scene.commit_of(second).await?, scene.commit_of(third).await?);
        if later <= earlier {
            return Err(Failure::unequal("the commit of the later act", &("one after", earlier), &later));
        }
        Ok(())
    })
}

#[test]
fn sealed_a_removed_path_row_is_named_with_its_commit() -> Result<(), Failure> {
    run(async {
        let scene = scene().await?;
        let (first, _units) = scene.starts(2).await?;
        let (_second, _more) = scene.starts(1).await?;
        let (statement, values) = Query::delete()
            .from_table(PathColumn::Table)
            .and_where(Expr::col(PathColumn::Tx).eq(id_is(first)))
            .and_where(Expr::col(PathColumn::Level).eq(Expr::val(Cell::Int(0).value())))
            .build(PostgresQueryBuilder);
        Tamper::of(&scene.lane.url).await?.send(statement, values.0).await?;
        exactly("a removed leaf node", &scene.report().await?, vec![Finding::<engine::refusal::Refusal>::WallPathChanged { commit: scene.commit_of(first).await? }])
    })
}

/// A wall whose node has been joined, left and joined again by one member: the transactions of the leave and the rejoin.
async fn membership_history() -> Result<(Scene, Uuid, Uuid), Failure> {
    let scene = scene().await?;
    let member = scene.world.starting()?;
    ok(scene.writer.apply(scene.world.starts(&member)?).await, "start the member")?;
    let node = grant_node(&scene.lane.walls, &scene.writer, Operation::Leave).await?;
    ok(scene.writer.apply(scene.world.command("join", Vec::new())?.joining(&member, &node)).await, "join")?;
    let left = applied(scene.writer.apply(scene.world.command("leave", Vec::new())?.leaving(&member, &node)).await, "leave")?.transaction();
    let rejoined = applied(scene.writer.apply(scene.world.command("rejoin", Vec::new())?.joining(&member, &node)).await, "rejoin")?.transaction();
    Ok((scene, left, rejoined))
}

#[test]
fn sealed_a_broken_run_of_memberships_is_named_with_the_commit_that_breaks_it() -> Result<(), Failure> {
    run(async {
        let (scene, left, rejoined) = membership_history().await?;
        exactly("the clean history", &scene.report().await?, Vec::new())?;
        let history: Vec<Change<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, MembershipColumn::Table).await?;
        if !history.iter().any(|row| row.transaction() == left) {
            return Err(Failure::missing("membership row the leave wrote", &history));
        }
        let (statement, values) =
            Query::delete().from_table(MembershipColumn::Table).and_where(Expr::col(MembershipColumn::Transaction).eq(id_is(left))).build(PostgresQueryBuilder);
        Tamper::of(&scene.lane.url).await?.send(statement, values.0).await?;
        let (leaving, rejoining) = (scene.commit_of(left).await?, scene.commit_of(rejoined).await?);
        exactly(
            "a removed membership row",
            &scene.report().await?,
            vec![
                Finding::<engine::refusal::Refusal>::RowRemoved { commit: leaving, table: Table::Memberships },
                Finding::<engine::refusal::Refusal>::MembershipRunBroken { commit: rejoining, run: Run::Sequence },
                Finding::<engine::refusal::Refusal>::MembershipRunBroken { commit: rejoining, run: Run::Place },
                Finding::<engine::refusal::Refusal>::MembershipRunBroken { commit: rejoining, run: Run::CountAfter },
            ],
        )
    })
}

/// The commands of one wall and the rows they leave: every version and every path node, as text, sorted.
struct Replayed {
    outcomes: Vec<Outcome>,
    versions: Vec<String>,
    path: Vec<String>,
    root: [u8; 32],
}

async fn image(lane: &Lane, writer: &Writer) -> Result<(Vec<String>, Vec<String>, [u8; 32]), Failure> {
    let versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, writer, VersionColumn::Table).await?;
    let path: Vec<PathRow<base::mark::Read>> = rows(&lane.walls, writer, PathColumn::Table).await?;
    let mut shown_versions: Vec<String> = versions.iter().map(|row| format!("{row:?}")).collect();
    let mut shown_path: Vec<String> = path.iter().map(|row| format!("{row:?}")).collect();
    shown_versions.sort();
    shown_path.sort();
    Ok((shown_versions, shown_path, recomputed_root(lane, writer).await?))
}

async fn applied_all(lane: &Lane, writer: &Writer, commands: &[Command]) -> Result<Replayed, Failure> {
    let mut outcomes = Vec::new();
    for command in commands {
        outcomes.push(writer.apply(command.clone()).await?);
    }
    let (versions, path, root) = image(lane, writer).await?;
    Ok(Replayed { outcomes, versions, path, root })
}

/// The wall's commands after its founding: the declaration, then starts and changes whose order matters (a change needs its
/// start).
fn commands(world: &World, units: &[Starting]) -> Result<Vec<Command>, Failure> {
    let mut list: Vec<Command> = vec![world.bootstrap()?.into()];
    for unit in units {
        list.push(world.starts(unit)?);
    }
    for (number, unit) in units.iter().enumerate() {
        list.push(world.command("change", Vec::new())?.changing(Changing::new(unit.unit()).stating(world.fact(&format!("renamed {number}"))?)));
    }
    Ok(list)
}

/// The wall of `founded` founded again on `lane`, for a replay on the times of `outcomes`, the founding act's first.
async fn refounded(lane: &Lane, founded: &Founded, by: &Header<engine::cause::Cause, base::mark::Read>, outcomes: Vec<Outcome>) -> Result<Writer, Failure> {
    let (writer, outcome) = lane
        .walls
        .refound(by, Clock::Replay(outcomes), founded.world.origin_key()?.public(), founded.founding.clone())
        .await?;
    ok(Ok(outcome), "the founding act of the replay")?;
    Ok(writer)
}

#[test]
fn deterministic_the_commands_in_order_on_a_second_database_give_the_same_rows_and_root_and_in_another_order_they_do_not() -> Result<(), Failure> {
    run(async {
        let first_lane = lane_of(8).await?;
        let founded = found(&first_lane, World::new(), &ALL).await?;
        let world = founded.world.clone();
        let units = vec![world.starting()?, world.starting()?, world.starting()?];
        let list = commands(&world, &units)?;
        let first = applied_all(&first_lane, &founded.writer, &list).await?;
        if first.outcomes.iter().any(|outcome| !matches!(outcome, Outcome::Applied(_))) {
            return Err(Failure::unequal("every command of the scenario", &"Applied", &first.outcomes));
        }
        let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&first_lane.walls, &founded.writer, store::transaction::Column::Table).await?;
        let by = headers.into_iter().find(|header| header.wall() == world.wall).ok_or_else(|| Failure::missing("recorded transaction of the wall", &world.wall))?;
        let mut times = vec![founded.outcome.clone()];
        times.extend(first.outcomes.clone());

        let second_lane = lane_under(8, Arc::clone(&first_lane.keys)).await?;
        let second_writer = refounded(&second_lane, &founded, &by, times.clone()).await?;
        let second = applied_all(&second_lane, &second_writer, &list).await?;
        if second.outcomes != first.outcomes || second.versions != first.versions || second.path != first.path || second.root != first.root {
            return Err(Failure::unequal("the outcomes, versions, path and root of the second database", &(&first.outcomes, &first.versions, &first.path, first.root), &(&second.outcomes, &second.versions, &second.path, second.root)));
        }

        // The same commands after the founding act and the declaration, last to first: the changes meet no unit and are refused.
        let (head, tail) = list.split_at(1);
        let mut backwards: Vec<Command> = head.to_vec();
        backwards.extend(tail.iter().rev().cloned());
        let third_lane = lane_under(8, Arc::clone(&first_lane.keys)).await?;
        let third_writer = refounded(&third_lane, &founded, &by, times).await?;
        let third = applied_all(&third_lane, &third_writer, &backwards).await?;
        if third.root == first.root || third.path == first.path {
            return Err(Failure::unequal("the path and the root of the reverse order", &"others than the first order's", &(&third.path, third.root)));
        }
        Ok(())
    })
}
