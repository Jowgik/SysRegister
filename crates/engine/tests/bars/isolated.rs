//! Isolation (bar 8): nothing of a write is visible before its commit. A reader polls the record while a writer applies
//! commands. Each poll reads the record through the engine's typed read, one unit's table at a time, the table that can hold the
//! partner last (a command's rows are written in one database transaction, so a row read first has its partner committed before
//! the partner's table is read): no row may stand without the rows its command wrote with it: no transaction without its
//! version, no fact, line of value or version without its transaction. A poll that saw a half-written command would count it.
//! The reader must also have seen the record grow, so it ran while the writes ran. The writer decides from what it has read
//! inside its own database transaction and no other writer serves its wall (rule 6).

use crate::common::{Failure, Mounting as _, World, count, founded, lane, rows, run};
use base::id::Uuid;
use engine::read::Read;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::Writer;
use record::fact::FactRow;
use record::state::VersionRow;
use record::value::HoldingRow;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use store::record::state::VersionColumn;
use store::stored::Cell;
use store::transaction::Column as TransactionColumn;
use transaction::Header;

/// How many rows of the unit `A` have no row of the unit `B` with the same transaction: `A`'s rows are read first, then `B`'s.
async fn dangling<A, B>(walls: &Walls, by: &Writer, of: fn(&A) -> Uuid, partner: fn(&B) -> Uuid) -> Result<i64, Failure>
where
    A: store::stored::Reads,
    B: store::stored::Reads,
    Refusal: From<A::Refusal> + From<B::Refusal>,
{
    let held: Vec<A> = walls.select(by, &Read::<A>::of()?).await?;
    let partners: BTreeSet<Uuid> = walls.select::<B>(by, &Read::<B>::of()?).await?.iter().map(partner).collect();
    Ok(i64::try_from(held.iter().filter(|row| !partners.contains(&of(row))).count())?)
}

/// What a reader saw: the most rows of any kind found without their partner, and how many different sizes of the record.
#[derive(Debug)]
struct Seen {
    worst: i64,
    sizes: usize,
}

/// `declared` is the transactions that hold no version before any start runs: a declaring command changes no unit (JG064), so
/// the first command is one such transaction, and only more than that is a command seen without the rest of it.
async fn poll(walls: Arc<Walls>, writer: Writer, done: Arc<AtomicBool>, declared: i64) -> Result<Seen, Failure> {
    let mut sizes: BTreeSet<i64> = BTreeSet::new();
    let mut worst = 0_i64;
    while !done.load(Ordering::SeqCst) {
        let no_version = dangling::<Header<engine::cause::Cause, base::mark::Read>, VersionRow<base::mark::Read>>(&walls, &writer, Header::<engine::cause::Cause, _>::id, VersionRow::tx).await?;
        let version_alone = dangling::<VersionRow<base::mark::Read>, Header<engine::cause::Cause, base::mark::Read>>(&walls, &writer, VersionRow::tx, Header::<engine::cause::Cause, _>::id).await?;
        let fact_alone = dangling::<FactRow<base::mark::Read>, Header<engine::cause::Cause, base::mark::Read>>(&walls, &writer, FactRow::tx, Header::<engine::cause::Cause, _>::id).await?;
        let line_alone = dangling::<HoldingRow<base::mark::Read>, Header<engine::cause::Cause, base::mark::Read>>(&walls, &writer, HoldingRow::tx, Header::<engine::cause::Cause, _>::id).await?;
        worst = [no_version.checked_sub(declared).ok_or(Failure::overflow("a count of transactions with no version"))?,version_alone, fact_alone, line_alone].into_iter().fold(worst, std::cmp::max);
        let _first = sizes.insert(walls.count::<Header<engine::cause::Cause, base::mark::Read>>(&writer, &Read::<Header<engine::cause::Cause, base::mark::Read>>::of()?).await?);
    }
    Ok(Seen { worst, sizes: sizes.len() })
}

#[test]
fn isolated_no_row_of_a_command_is_seen_without_the_rest_of_it() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = founded(&mut world, engine::writer::Clock::System).await?;
        world.boot(&writer).await?;
        let declared = dangling::<Header<engine::cause::Cause, base::mark::Read>, VersionRow<base::mark::Read>>(&lane.walls, &writer, Header::<engine::cause::Cause, _>::id, VersionRow::tx).await?;
        let done = Arc::new(AtomicBool::new(false));
        let readers: Vec<_> = (0_i32..3_i32).map(|_n| tokio::spawn(poll(Arc::clone(&lane.walls), writer.clone(), Arc::clone(&done), declared))).collect();
        let open = World::sides(true, true);
        for _command in 0_i32..400_i32 {
            let _started = world.began(&writer, open.clone(), 0, "a start").await?;
        }
        done.store(true, Ordering::SeqCst);
        for reader in readers {
            let seen = reader.await??;
            if seen.worst != 0 {
                return Err(Failure::unequal("the rows a reader saw without the rest of their command", &0, &seen.worst));
            }
            if seen.sizes < 3 {
                return Err(Failure::unequal("the sizes a reader saw the record in while the writes ran, at least", &3, &seen.sizes));
            }
        }
        let held = count(&lane.walls, &writer, TransactionColumn::Table).await?;
        let wanted = i64::try_from(world.moves_to_valued_kinds().await?.len())?.checked_add(402).ok_or(Failure::overflow("a count of transactions"))?;
        // 400 starts, the founding act, the first command and the moves the boot makes to the kinds of a unit that holds value.
        if held == wanted { Ok(()) } else { Err(Failure::unequal("the transactions", &wanted, &held)) }
    })
}

#[test]
fn isolated_a_typed_read_of_one_wall_returns_none_of_another_walls_rows_with_the_same_values() -> Result<(), Failure> {
    run(async {
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let lane = lane().await?;
        let writer_a = lane.found(&mut a, engine::writer::Clock::System).await?;
        let writer_b = lane.found(&mut b, engine::writer::Clock::System).await?;
        (a.wall, b.wall) = (writer_a.wall(), writer_b.wall());
        a.boot(&writer_a).await?;
        b.boot(&writer_b).await?;
        let open = World::sides(true, true);
        for _unit in 0_i32..3_i32 {
            let _in_a = a.began(&writer_a, open.clone(), 0, "a unit of wall a").await?;
        }
        for _unit in 0_i32..5_i32 {
            let _in_b = b.began(&writer_b, open.clone(), 0, "a unit of wall b").await?;
        }
        let first = Read::<VersionRow<base::mark::Read>>::of()?.equals(VersionColumn::Version, Cell::Int(1));
        let seen_by_a: Vec<VersionRow<base::mark::Read>> = lane.walls.select(&writer_a, &first).await?;
        let seen_by_b: Vec<VersionRow<base::mark::Read>> = lane.walls.select(&writer_b, &first).await?;
        if seen_by_a.is_empty() || seen_by_b.is_empty() {
            return Err(Failure::unequal("the first versions read in wall a and in wall b", "some in each", &(seen_by_a.len(), seen_by_b.len())));
        }
        if seen_by_a.iter().any(|version| version.wall() != a.wall) || seen_by_b.iter().any(|version| version.wall() != b.wall) {
            return Err(Failure::unequal("the rows a typed read returned, each of its own wall", &(a.wall, b.wall), &(&seen_by_a, &seen_by_b)));
        }
        let all_of_a = rows::<VersionRow<base::mark::Read>>(&lane.walls, &writer_a, VersionColumn::Table).await?;
        let counted_by_a = lane.walls.count::<VersionRow<base::mark::Read>>(&writer_a, &first).await?;
        if all_of_a.iter().any(|version| version.wall() != a.wall) || i64::try_from(seen_by_a.len())? != counted_by_a {
            return Err(Failure::unequal("wall a's first versions read, as many as counted, every version of wall a", &counted_by_a, &(seen_by_a.len(), &all_of_a)));
        }
        let own_first = all_of_a.iter().filter(|version| version.version() == 1).count();
        if own_first == seen_by_a.len() && seen_by_a.len() < seen_by_b.len() {
            Ok(())
        } else {
            Err(Failure::unequal("the first versions wall a read, those it holds and fewer than wall b read", &own_first, &(seen_by_a.len(), seen_by_b.len())))
        }
    })
}
