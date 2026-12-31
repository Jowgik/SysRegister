//! The separate sealer against the engine (design.md E5, section 8 and section 11, "Store rolled back | Detected against the
//! anchored head"; design-gates.md gate 1, "The seal's head is held where the engine cannot write, and the verifier checks
//! against that head", and gate 3, "A removed tail is detectable"). The sealer reads the log the engine stored, signs each
//! head with a key the engine process is never given, and writes it to a head store that is not the record's database; the
//! engine verifies the wall against the latest signed head. Each tampering is named beside the clean case. The engine crate has
//! no dependency on the sealer, so no path of it reaches the key or the write (compile proof:
//! tests/compile-proof/programs/engine/head-store-write-is-the-sealers.rs and its control).

use crate::common::{Failure, Mounting as _, Lane, World, applied, fresh, recorded, run, trigger_of};
use crate::common::rows;
use crate::common::refused;
use engine::bind::Param;
use engine::cause::{Cause, Held};
use engine::refusal::Refusal;
use engine::sealing::held::Why;
use engine::sealing::BlockColumn;
use record::start::Start;
use store::record::start::StartColumn;
use engine::walls::{Anchor, Walls};
use engine::writer::{Clock, Writer};
use base::id::Uuid;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::transaction::Column as TransactionColumn;
use store::stored::Cell;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::head::{Anchored, HeadSource};
use seal::refusal::Refusal as SealRefusal;
use seal::table::Table as SealTable;
use sealer::signing::{Outcome, Sealer};
use sealer::store::MemoryHeads;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::sync::Arc;
use seal::verify::Finding;
pub(crate) use fixture::shared::{id_is};

/// A wall with five commits made through its writer: the first declares, the second starts a unit, the rest change it.
struct Scene {
    world: World,
    lane: Lane,
    writer: Writer,
    url: String,
    transactions: Vec<Uuid>,
}

impl Scene {
    /// The number of the scene's last commit, read from the commits the scene made.
    fn last(&self) -> Result<i64, Failure> {
        Ok(i64::try_from(self.transactions.len())?)
    }

    /// The number of the commit before the last.
    fn before_last(&self) -> Result<i64, Failure> {
        self.last()?.checked_sub(1).ok_or(Failure::overflow("the number of the commit before the last"))
    }
}

async fn built() -> Result<Scene, Failure> {
    let mut world = World::mounting();
    let (walls, url, keys) = fresh(8).await?;
    let lane = Lane { walls: Arc::new(walls), keys, url: url.clone() };
    let writer = lane.found(&mut world, Clock::System).await?;
    // Five commits: the founding act, the declarations, the treasury, a unit and the value the treasury gives it.
    let mut transactions = vec![applied(Ok(world.founded()?), "the founding act")?.transaction()];
    transactions.push(applied(writer.apply(world.bootstrap()?).await, "the first command")?.transaction());
    for moving in world.moves_to_valued_kinds().await? {
        transactions.push(applied(writer.apply(moving).await, "the move to a kind of a unit that holds value")?.transaction());
    }
    transactions.push(applied(writer.apply(world.opens_treasury()?).await, "the treasury")?.transaction());
    let (start, unit) = world.start(World::sides(true, true))?;
    transactions.push(applied(writer.apply(start).await, "a start")?.transaction());
    transactions.push(applied(writer.apply(world.change(unit, 100)?).await, "a change")?.transaction());
    Ok(Scene { world, lane, writer, url, transactions })
}

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [7_u8; 32])
}

impl Scene {
    fn wall(&self) -> Uuid {
        self.world.wall
    }

    /// The sealer reads the log the engine stored and signs every head it has not signed into `heads`.
    async fn sealed_into(&self, sealer: &Sealer, heads: &mut MemoryHeads) -> Result<usize, Failure> {
        let log = self.lane.walls.stored_chain(&self.writer).await?;
        match sealer.seal_log(log, heads).await? {
            Outcome::Signed(count) => Ok(count),
            Outcome::Withheld(report) => Err(Failure::unequal("the findings for which the sealer withheld an intact log", "none", report.findings())),
        }
    }

    async fn verify(&self, heads: &MemoryHeads) -> Result<Vec<Finding<Refusal>>, Failure> {
        let key = sealer(self.wall()).key();
        Ok(self.lane.walls.verify_anchored(&self.writer, heads, &key).await?.findings().to_vec())
    }

    async fn tamper(&self) -> Result<Tamper, Failure> {
        let pool = PgPoolOptions::new().max_connections(2).connect(&self.url).await?;
        Ok(Tamper { pool })
    }
}

/// A superuser outside the engine, removing rows with statements sea-query builds.
struct Tamper {
    pool: PgPool,
}

impl Tamper {
    async fn delete(&self, statement: &mut sea_query::DeleteStatement) -> Result<(), Failure> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&self.pool).await?;
        if done.rows_affected() == 0 { Err(Failure::missing("row the tampering touched", &sql)) } else { Ok(()) }
    }

    /// The block of commit `number` removed.
    async fn remove_block(&self, wall: Uuid, number: i64) -> Result<(), Failure> {
        self.delete(
            Query::delete()
                .from_table(BlockColumn::Table)
                .and_where(Expr::col(BlockColumn::Wall).eq(id_is(wall)))
                .and_where(Expr::col(BlockColumn::Sequence).eq(Expr::val(Cell::Int(number).value()))),
        )
        .await
    }

    /// Everything a change commit wrote that no other commit's rows name, the block included: the commit as if it never was.
    async fn remove_commit(&self, wall: Uuid, number: i64, tx: Uuid) -> Result<(), Failure> {
        self.remove_block(wall, number).await?;
        self.delete(Query::delete().from_table(VersionColumn::Table).and_where(Expr::col(VersionColumn::Tx).eq(id_is(tx)))).await?;
        self.delete(Query::delete().from_table(HoldingColumn::Table).and_where(Expr::col(HoldingColumn::Tx).eq(id_is(tx)))).await?;
        self.delete(Query::delete().from_table(store::transaction::path::Column::Table).and_where(Expr::col(store::transaction::path::Column::Transaction).eq(id_is(tx)))).await?;
        self.delete(Query::delete().from_table(store::action::node::Column::Table).and_where(Expr::col(store::action::node::Column::Transaction).eq(id_is(tx)))).await?;
        self.delete(Query::delete().from_table(engine::wall_path::PathColumn::Table).and_where(Expr::col(engine::wall_path::PathColumn::Tx).eq(id_is(tx)))).await?;
        self.delete(Query::delete().from_table(engine::recorded::row::CommandColumn::Table).and_where(Expr::col(engine::recorded::row::CommandColumn::Tx).eq(id_is(tx)))).await?;
        self.delete(Query::delete().from_table(TransactionColumn::Table).and_where(Expr::col(TransactionColumn::Id).eq(id_is(tx)))).await
    }
}

fn exactly(what: &str, found: &[Finding<Refusal>], mut want: Vec<Finding<Refusal>>) -> Result<(), Failure> {
    let mut found = found.to_vec();
    found.sort();
    want.sort();
    if found == want { Ok(()) } else { Err(Failure::unequal("the findings, exactly", &want, &found).within(what)) }
}

#[test]
fn sealed_the_sealer_signs_what_the_engine_stored_and_the_wall_verifies_against_the_signed_head() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let mut heads = MemoryHeads::signed_by(sealer.key());
        // Beside the sealed case: with no head signed yet the wall verifies against nothing and is clean.
        exactly("the wall before any head is signed", &scene.verify(&heads).await?, Vec::new())?;
        let signed = scene.sealed_into(&sealer, &mut heads).await?;
        if signed != scene.transactions.len() {
            return Err(Failure::unequal("the heads the sealer signed, one a commit", &scene.transactions.len(), &signed));
        }
        exactly("the wall against its latest signed head", &scene.verify(&heads).await?, Vec::new())?;
        let again = scene.sealed_into(&sealer, &mut heads).await?;
        if again != 0 {
            return Err(Failure::unequal("the heads the sealer signed again", &0, &again));
        }
        match heads.latest(scene.wall()).await? {
            Anchored::Latest(head) if head.head().sequence() == scene.last()? => Ok(()),
            other @ (Anchored::Latest(_) | Anchored::Nothing) => Err(Failure::unequal("the commit of the head store's latest head, the last", &scene.last()?, &other)),
        }
    })
}

#[test]
fn audited_a_removed_tail_is_named_against_the_signed_head_whatever_rows_remain() -> Result<(), Failure> {
    run(async {
        // The last two blocks removed, their rows left: against the signed head the tail is named; the unsigned wall names only the
        // transactions no block seals.
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let mut heads = MemoryHeads::signed_by(sealer.key());
        let _signed = scene.sealed_into(&sealer, &mut heads).await?;
        let tamper = scene.tamper().await?;
        tamper.remove_block(scene.wall(), scene.last()?).await?;
        tamper.remove_block(scene.wall(), scene.before_last()?).await?;
        let (four, five) = (scene.transactions.iter().rev().nth(1).copied().ok_or_else(|| Failure::missing("commit before the last", &scene.transactions))?, scene.transactions.last().copied().ok_or_else(|| Failure::missing("last commit", &scene.transactions))?);
        exactly(
            "the last two blocks removed, head signed",
            &scene.verify(&heads).await?,
            vec![Finding::<Refusal>::TailRemoved { from: scene.before_last()?, to: scene.last()? }, Finding::<Refusal>::TransactionNotSealed { transaction: four }, Finding::<Refusal>::TransactionNotSealed { transaction: five }],
        )?;
        let blind = MemoryHeads::signed_by(sealer.key());
        exactly(
            "the same, with no head signed: the cut is not named",
            &scene.verify(&blind).await?,
            vec![Finding::<Refusal>::TransactionNotSealed { transaction: four }, Finding::<Refusal>::TransactionNotSealed { transaction: five }],
        )?;
        // The sealer will not sign the cut log.
        match sealer.seal_log(scene.lane.walls.stored_chain(&scene.writer).await?, &mut heads).await? {
            Outcome::Withheld(report) if report.findings() == [Finding::TailRemoved { from: scene.before_last()?, to: scene.last()? }] => {}
            Outcome::Withheld(report) => return Err(Failure::unequal("the findings a cut log is withheld for", "its tail removed", report.findings())),
            Outcome::Signed(count) => return Err(Failure::unequal("the heads the sealer signed of a cut log", &0, &count)),
        }

        // The last commit removed whole, block and rows: only the head out of the database's reach shows it.
        let scene = built().await?;
        let mut heads = MemoryHeads::signed_by(sealer.key());
        let _signed = scene.sealed_into(&sealer, &mut heads).await?;
        let last = scene.transactions.last().copied().ok_or_else(|| Failure::missing("last commit", &scene.transactions))?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, last).await?;
        scene.tamper().await?.remove_commit(scene.wall(), scene.last()?, last).await?;
        // The commit's trigger, action and node rows are left, and no transaction names them: each is named orphaned by the key it
        // carries (founder-rulings.md#hash-and-seal: "a row no commit names is named and never read").
        exactly(
            "the last commit removed whole, head signed",
            &scene.verify(&heads).await?,
            vec![
                Finding::<Refusal>::TailRemoved { from: scene.last()?, to: scene.last()? },
                Finding::<Refusal>::RowOrphaned { table: SealTable::Actions, key: last },
                Finding::<Refusal>::RowOrphaned { table: SealTable::NodeCurrent, key: last },
                Finding::<Refusal>::RowOrphaned { table: SealTable::NodeVersions, key: last },
                Finding::<Refusal>::RowOrphaned { table: SealTable::Triggers, key: trigger },
            ],
        )
    })
}

#[test]
fn audited_a_head_another_key_signed_is_refused_and_never_read_as_none() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let other = Sealer::for_wall(scene.wall(), [9_u8; 32]);
        let mut forged = MemoryHeads::signed_by(other.key());
        let _signed = scene.sealed_into(&other, &mut forged).await?;
        let key = sealer(scene.wall()).key();
        match scene.lane.walls.verify_anchored(&scene.writer, &forged, &key).await {
            Err(Refusal::Seal(SealRefusal::HeadSignatureRefused)) => {}
            Err(other_refusal) => return Err(Failure::unrefused(&SealRefusal::HeadSignatureRefused, &other_refusal).within("a forged head")),
            Ok(report) => return Err(Failure::unrefused(&SealRefusal::HeadSignatureRefused, report.findings()).within("a head another key signed")),
        }
        // Beside it: the same wall against the heads its own sealer signed is clean.
        let mut own = MemoryHeads::signed_by(key);
        let _signed = scene.sealed_into(&sealer(scene.wall()), &mut own).await?;
        exactly("the wall against its own sealer's heads", &scene.verify(&own).await?, Vec::new())
    })
}

/// A head store shared between the sealer's side and an engine's anchor: the sealer wrote it first, the engine reads it.
#[derive(Debug)]
struct Shared(std::sync::Mutex<MemoryHeads>);

impl HeadSource for Shared {
    fn latest(&self, wall: Uuid) -> std::pin::Pin<Box<dyn Future<Output = Result<Anchored, seal::refusal::Refusal>> + Send + '_>> {
        let held = self.0.lock().map(|heads| heads.clone()).map_err(|_poisoned| SealRefusal::PublishUnreachable);
        Box::pin(async move { held?.latest(wall).await })
    }

    fn at(&self, wall: Uuid, number: i64) -> std::pin::Pin<Box<dyn Future<Output = Result<Anchored, seal::refusal::Refusal>> + Send + '_>> {
        let held = self.0.lock().map(|heads| heads.clone()).map_err(|_poisoned| SealRefusal::PublishUnreachable);
        Box::pin(async move { held?.at(wall, number).await })
    }
}

impl Scene {
    /// A second engine over the scene's database, under its key service, resuming against `heads` checked by `key`.
    async fn second_engine(&self, heads: Arc<dyn HeadSource>, key: ed25519_dalek::VerifyingKey) -> Result<Walls, Failure> {
        let service: Arc<dyn engine::keys::KeyService> = self.lane.keys.clone();
        Ok(Walls::connect(&self.url, 2, service, Anchor::new(heads, key)).await?)
    }

    /// The scene's wall opened on a second engine.
    async fn opened_on(&self, walls: &Walls) -> Result<Writer, Refusal> {
        let by = recorded(&self.lane.walls, &self.writer).await.map_err(|_unrecorded| Refusal::WallNotOpen)?;
        walls.open(&by, Clock::System).await
    }
}

#[test]
fn enforced_a_writer_resumes_a_wall_only_against_its_signed_head() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let mut signed = MemoryHeads::signed_by(sealer.key());
        let count = scene.sealed_into(&sealer, &mut signed).await?;
        if count != scene.transactions.len() {
            return Err(Failure::unequal("the heads the sealer signed, one a commit", &scene.transactions.len(), &count));
        }
        let heads: Arc<dyn HeadSource> = Arc::new(Shared(std::sync::Mutex::new(signed)));
        let walls = scene.second_engine(heads, sealer.key()).await?;
        match scene.opened_on(&walls).await {
            Ok(_writer) => Ok(()),
            Err(refusal) => Err(Failure::from(refusal).within("a wall whose chain matches its latest signed head")),
        }
    })
}

#[test]
fn enforced_a_wall_whose_tail_was_cut_after_its_head_was_signed_takes_no_writer() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let mut signed = MemoryHeads::signed_by(sealer.key());
        let _count = scene.sealed_into(&sealer, &mut signed).await?;
        let tamper = scene.tamper().await?;
        tamper.remove_block(scene.wall(), scene.last()?).await?;
        tamper.remove_block(scene.wall(), scene.before_last()?).await?;
        let heads: Arc<dyn HeadSource> = Arc::new(Shared(std::sync::Mutex::new(signed)));
        let against_head = scene.second_engine(heads, sealer.key()).await?;
        match scene.opened_on(&against_head).await {
            Err(Refusal::ChainNotIntact(_report)) => {}
            Err(other) => return Err(Failure::unequal("a cut wall against its signed head", "ChainNotIntact", &other)),
            Ok(_writer) => return Err(Failure::unequal("a wall whose tail was cut after its head was signed", "ChainNotIntact", "a writer")),
        }
        // Beside the refusal: the same cut wall against an anchor that holds no head opens, so the refusal is the head's.
        let blind: Arc<dyn HeadSource> = Arc::new(Shared(std::sync::Mutex::new(MemoryHeads::signed_by(sealer.key()))));
        let without_head = scene.second_engine(blind, sealer.key()).await?;
        match scene.opened_on(&without_head).await {
            Ok(_writer) => Ok(()),
            Err(refusal) => Err(Failure::from(refusal).within("the cut wall against no head")),
        }
    })
}

#[test]
fn enforced_a_head_another_key_signed_stops_the_wall_at_open() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let other = Sealer::for_wall(scene.wall(), [9_u8; 32]);
        let mut forged = MemoryHeads::signed_by(other.key());
        let _count = scene.sealed_into(&other, &mut forged).await?;
        let heads: Arc<dyn HeadSource> = Arc::new(Shared(std::sync::Mutex::new(forged)));
        let walls = scene.second_engine(heads, sealer(scene.wall()).key()).await?;
        match scene.opened_on(&walls).await {
            Err(Refusal::Seal(SealRefusal::HeadSignatureRefused)) => Ok(()),
            Err(other_refusal) => Err(Failure::unrefused(&SealRefusal::HeadSignatureRefused, &other_refusal).within("a head another key signed")),
            Ok(_writer) => Err(Failure::unrefused(&SealRefusal::HeadSignatureRefused, "a writer").within("a wall opened against a head another key signed")),
        }
    })
}

#[test]
fn enforced_the_engine_crate_depends_on_no_crate_that_holds_the_key_or_the_head_store_write() -> Result<(), Failure> {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))?;
    let mut section = "";
    let mut runtime = Vec::new();
    let mut development = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
        } else if section == "[dependencies]" {
            runtime.push(line);
        } else if section == "[dev-dependencies]" {
            development.push(line);
        }
    }
    if runtime.iter().any(|line| line.starts_with("sealer")) {
        return Err(Failure::unequal("the engine's [dependencies], which reach no signing key and no write of the head store", "no sealer", &runtime));
    }
    if !runtime.iter().any(|line| line.starts_with("seal =")) {
        return Err(Failure::missing("dependency on the seal, whose read side the engine verifies with", &runtime));
    }
    if !development.iter().any(|line| line.starts_with("sealer")) {
        return Err(Failure::missing("dependency of the engine's tests on the sealer, the case beside this check", &development));
    }
    Ok(())
}

/// A head store that cannot be read: every answer is `PublishUnreachable`.
#[derive(Debug)]
struct Unreadable;

impl HeadSource for Unreadable {
    fn latest(&self, _wall: Uuid) -> std::pin::Pin<Box<dyn Future<Output = Result<Anchored, SealRefusal>> + Send + '_>> {
        Box::pin(std::future::ready(Err(SealRefusal::PublishUnreachable)))
    }

    fn at(&self, _wall: Uuid, _number: i64) -> std::pin::Pin<Box<dyn Future<Output = Result<Anchored, SealRefusal>> + Send + '_>> {
        Box::pin(std::future::ready(Err(SealRefusal::PublishUnreachable)))
    }
}

impl Scene {
    /// The unit the scene starts, read from the start row of its second last commit (the last is the change): the unit a
    /// rollback or a mismatch holds out.
    async fn unit(&self) -> Result<Uuid, Failure> {
        let start = self.transactions.iter().rev().nth(1).copied().ok_or_else(|| Failure::missing("commit of the start", &self.transactions))?;
        let starts: Vec<Start<base::mark::Read>> = rows(&self.lane.walls, &self.writer, StartColumn::Table).await?;
        starts.iter().find(|row| row.tx() == start).map(Start::<base::mark::Read>::unit).ok_or_else(|| Failure::missing("unit the transaction started", &start))
    }

    /// The scene's heads signed into a second engine over the same database, and the writer opened against them.
    async fn second_writer(&self, sealer: &Sealer) -> Result<Writer, Failure> {
        let mut signed = MemoryHeads::signed_by(sealer.key());
        let _signed = self.sealed_into(sealer, &mut signed).await?;
        let heads: Arc<dyn HeadSource> = Arc::new(Shared(std::sync::Mutex::new(signed)));
        let walls = self.second_engine(heads, sealer.key()).await?;
        Ok(self.opened_on(&walls).await?)
    }
}

#[test]
fn audited_a_store_behind_the_head_holds_out_the_units_of_its_last_commit_with_its_own_code() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let writer = scene.second_writer(&sealer).await?;
        let unit = scene.unit().await?;
        // The last block removed: the store's last sealed transaction is one behind the head.
        scene.tamper().await?.remove_block(scene.wall(), scene.last()?).await?;
        let held = writer.restore().await?;
        if !held.iter().any(|held| held.unit() == unit && *held.why() == Why::StoreRolledBack) {
            return Err(Failure::unequal("the units held out, the one behind the head among them", &(unit, Why::StoreRolledBack), &held));
        }
        // The refusal persists: a command touching the unit is refused with the rollback's own code.
        let _denied = refused(writer.apply(scene.world.change(unit, 1)?).await, &Cause::Held(Held::StoreRolledBack), "a command on the unit behind the head")?;
        Ok(())
    })
}

#[test]
fn audited_a_store_ahead_of_the_head_holds_out_the_units_it_adds_with_the_mismatch_code() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let writer = scene.second_writer(&sealer).await?;
        let unit = scene.unit().await?;
        // One more sealed transaction the signed head does not name: the store is ahead of the head.
        let _written = applied(writer.apply(scene.world.change(unit, 1)?).await, "a commit past the head")?;
        let held = writer.restore().await?;
        if !held.iter().any(|held| held.unit() == unit && *held.why() == Why::HeadMismatch) {
            return Err(Failure::unequal("the units held out, the one the store added past the head among them", &(unit, Why::HeadMismatch), &held));
        }
        let _denied = refused(writer.apply(scene.world.change(unit, 1)?).await, &Cause::Held(Held::TagOrHeadMismatch), "a command on the unit the store added past the head")?;
        Ok(())
    })
}

#[test]
fn audited_a_store_that_matches_the_head_proceeds_with_nothing_held() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let writer = scene.second_writer(&sealer).await?;
        let held = writer.restore().await?;
        if held.is_empty() { Ok(()) } else { Err(Failure::unequal("the units a store at its head holds out", "none", &held)) }
    })
}

#[test]
fn enforced_a_store_whose_head_cannot_be_read_refuses_rather_than_passing() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let sealer = sealer(scene.wall());
        let heads: Arc<dyn HeadSource> = Arc::new(Unreadable);
        let walls = scene.second_engine(heads, sealer.key()).await?;
        match scene.opened_on(&walls).await {
            Err(Refusal::Seal(SealRefusal::PublishUnreachable)) => Ok(()),
            Err(other) => Err(Failure::unrefused(&SealRefusal::PublishUnreachable, &other).within("a head store that cannot be read")),
            Ok(_writer) => Err(Failure::unrefused(&SealRefusal::PublishUnreachable, "a writer").within("a wall opened against a head store that cannot be read")),
        }
    })
}
