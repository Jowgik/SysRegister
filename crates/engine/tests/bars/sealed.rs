//! The seal in the writer (founder-rulings.md#hash-and-seal: "if it's tempared, we have to show it's
//! tempered"; "I want to create an unbroken chain of hashes, similar to blockchain"). Every commit of a wall writes its block
//! in the same database transaction; verifying names each tampering as its own `Finding`; a clean wall gives none; replay in
//! commit order gives the same heads and reverse order does not; a failed command writes no block. A tampering is done as a
//! superuser, outside the engine, with statements sea-query builds. A published head (design/rulings.md R9) is not built:
//! where a check needs one, the test holds the head the writer sealed, as the target would.

use crate::common::{Failure, Mounting as _, Lane, World, count, founded, image, ok, recorded, rows, run, trigger_of};
use engine::bind::Param;
use engine::command::{Changing, Command};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::sealing::{BlockColumn, BlockRow};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use store::action::fact::Column as ActionFactColumn;
use store::declaration::end::{EndColumn, Ends};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use store::declaration::fact::FactDeclarationColumn;
use store::declaration::measure::MeasureColumn;
use node::fact::{Ask, Decision};
use node::{Current as NodeCurrent, VersionRow as NodeVersionRow};
use store::node::{CurrentColumn as NodeCurrentColumn, FactColumn as NodeFactColumn, VersionColumn as NodeVersionColumn};
use base::id as attribute;
use store::record::start::StartColumn;
use store::transaction::fact::Column as TransactionFactColumn;
use store::trigger::fact::Column as TriggerFactColumn;
use engine::command::{Declare};
use base::fact::{FactValue, Need};
use store::record::fact::FactColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, Table, Value};
use seal::head::SignedHead;
use sealer::signing::Sealer;
use seal::publish::Publication;
use seal::sequence;
use seal::table::Table as SealTable;
use seal::tip::Last;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::sync::Arc;
use store::transaction::path::Column as PathColumn;
use store::transaction::Column as TransactionColumn;
use base::id::{self, Uuid};
use store::stored::{Cell, RowColumn};
use seal::verify::Finding;
use seal::verify::Report;
use transaction::Header;
pub(crate) use fixture::shared::{id_is};



/// A wall with eight commits made through its writer: the units a, b and c, and which commit each transaction was.
struct Scene {
    world: World,
    lane: Lane,
    writer: Writer,
    url: String,
    transactions: Vec<Uuid>,
    units: (Uuid, Uuid, Uuid),
    list: Vec<Command>,
    /// How many of the wall's commits are the moves to the kinds of a unit that holds value, which the world's boot makes after the
    /// second commit: a number below counts the scene's own commits, so that a commit the boot adds moves no position.
    moves: i64,
}

/// The scene's commands and the three units it starts, a, b and c.
#[derive(Debug)]
struct Scripted {
    list: Vec<Command>,
    units: (Uuid, Uuid, Uuid),
}

fn tx_of(outcome: &Outcome) -> Result<Uuid, Failure> {
    match outcome {
        Outcome::Applied(done) => Ok(done.transaction()),
        Outcome::Refused(done) => Ok(done.transaction()),
        Outcome::Repeated(done) => Err(Failure::unequal("an outcome of the scene", "a transaction of its own", done)),
        Outcome::Unproven(refusal) => Err(Failure::from(refusal.clone()).within("an unproven trigger in the scene")),
    }
}

/// The twelve commands of the scene: the declarations, the treasury, a and b started, a given 100, a changed, a transfer of two
/// paths, a fact of a, a refused overdraw, b given 7, c started and c given 7 and 3. Each command holds one primitive
/// (design.md 4.2), so a start, a path and a fact are commands of their own.
async fn commands(world: &World) -> Result<Scripted, Failure> {
    let open = World::sides(true, true);
    let tight = World::sides(false, true);
    let (start_a, start_b, start_c) = (world.valued_starting(tight)?, world.valued_starting(open.clone())?, world.valued_starting(open.clone())?);
    let (a, b, c) = (start_a.unit(), start_b.unit(), start_c.unit());
    let transfer = vec![world.path(5, a, b)?, world.path(-5, b, a)?];
    // The first commit is the wall's founding act; the second is its first command, which declares the attribute and the measure
    // and does nothing else (JG064); the treasury starts in the third, a and b in the fourth.
    let both = world.command("start a and b", Vec::new())?.starting(start_a).starting(start_b);
    let mut list: Vec<Command> = vec![world.bootstrap()?.into()];
    list.extend(world.moves_to_valued_kinds().await?);
    list.extend([
        world.opens_treasury()?,
        both,
        world.change(a, 100)?,
        world.change(a, -30)?,
        world.command("a transfer", transfer)?,
        world.command("a fact of a", Vec::new())?.changing(Changing::new(a).stating(world.fact("sold")?)),
        world.change(a, -80)?,
        world.change(b, 7)?,
        world.starts(&start_c)?,
        world.change(c, 7)?,
        world.change(c, 3)?,
    ]);
    Ok(Scripted { list, units: (a, b, c) })
}

async fn built() -> Result<Scene, Failure> {
    let mut world = World::mounting();
    let lane = crate::common::lane_of(8).await?;
    let url = lane.url.clone();
    let writer = lane.found(&mut world, Clock::System).await?;
    world.wall = writer.wall();
    let Scripted { list, units } = commands(&world).await?;
    let mut transactions = vec![tx_of(&world.founded()?)?];
    for command in &list {
        transactions.push(tx_of(&writer.apply(command.clone()).await?)?);
    }
    let moves = i64::try_from(world.moves_to_valued_kinds().await?.len())?;
    Ok(Scene { world, lane, writer, url, transactions, units, list, moves })
}

impl Scene {
    fn wall(&self) -> Uuid {
        self.world.wall
    }

    /// The place of the scene's own commit `number` in the wall: the founding act is 1, the bootstrap 2, and every commit from 3 comes
    /// after the moves the boot made.
    fn place(&self, number: i64) -> Result<i64, Failure> {
        if number > 2 { number.checked_add(self.moves).ok_or(Failure::overflow("the place of a commit in the wall")) } else { Ok(number) }
    }

    /// The transaction of commit `number`, counted from 1 over the scene's own commits.
    fn commit(&self, number: usize) -> Result<Uuid, Failure> {
        let wall = self.place(i64::try_from(number)?)?;
        let number = usize::try_from(wall)?;
        let place = number.checked_sub(1).ok_or(Failure::overflow("the place of a commit numbered from 1"))?;
        self.transactions.get(place).copied().ok_or_else(|| Failure::missing("commit of the scene by its number", &number))
    }

    async fn verify(&self, published: &Publication) -> Result<Report<Refusal>, Failure> {
        Ok(self.lane.walls.verify(&self.writer, published).await?)
    }

    /// The block as the writer sealed it, read back from the blocks table.
    async fn block(&self, number: i64) -> Result<BlockRow<base::mark::Read>, Failure> {
        let number = self.place(number)?;
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&self.lane.walls, &self.writer, BlockColumn::Table).await?;
        blocks.into_iter().find(|row| row.sequence() == number).ok_or_else(|| Failure::missing("block of the number", &number))
    }

    /// What the publication target would hold for commit `number`.
    async fn published(&self, number: i64) -> Result<Publication, Failure> {
        let row = self.block(number).await?;
        let sealer = Sealer::for_wall(self.wall(), [7_u8; 32]);
        let claim = SignedHead::parse(self.wall(), row.sequence(), &row.head(), &[0_u8; 64])?;
        Ok(Publication::Latest(sealer.sign(claim.head())?.published(&sealer.key())?))
    }

    async fn tamper(&self) -> Result<Tamper, Failure> {
        let pool = PgPoolOptions::new().max_connections(2).connect(&self.url).await?;
        Ok(Tamper { pool })
    }
}

/// A superuser outside the engine, changing and removing rows with statements sea-query builds.
struct Tamper {
    pool: PgPool,
}

impl Tamper {
    async fn run(&self, sql: String, values: Vec<Value>) -> Result<(), Failure> {
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&self.pool).await?;
        if done.rows_affected() == 0 { Err(Failure::missing("row the tampering touched", &sql)) } else { Ok(()) }
    }

    async fn update(&self, statement: &mut sea_query::UpdateStatement) -> Result<(), Failure> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        self.run(sql, values.0).await
    }

    async fn delete(&self, statement: &mut sea_query::DeleteStatement) -> Result<(), Failure> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        self.run(sql, values.0).await
    }

    /// The block of commit `number` removed: its entries are columns of the row.
    async fn remove_block(&self, wall: Uuid, number: i64) -> Result<(), Failure> {
        let at = Expr::val(Cell::Int(number).value());
        self.delete(
            Query::delete()
                .from_table(BlockColumn::Table)
                .and_where(Expr::col(BlockColumn::Wall).eq(id_is(wall)))
                .and_where(Expr::col(BlockColumn::Sequence).eq(at)),
        )
        .await
    }
}

fn seq(number: i64) -> Result<i64, Failure> {
    Ok(sequence::parse(number)?)
}

/// The report must name exactly these findings, no more and no fewer.
fn exactly(what: &str, report: &Report<Refusal>, want: &[Finding<Refusal>]) -> Result<(), Failure> {
    if report.findings() == want { Ok(()) } else { Err(Failure::unequal("the findings, exactly", want, report.findings()).within(what)) }
}

#[test]
fn audited_every_commit_of_a_wall_wrote_its_block_and_a_clean_wall_gives_no_finding() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let blocks = count(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        let commits = scene.place(13)?;
        if blocks != commits {
            return Err(Failure::unequal("the blocks, one a commit, a refusal included", &commits, &blocks));
        }
        let report = scene.verify(&Publication::Nothing).await?;
        exactly("a clean wall", &report, &[])?;
        let reported = usize::try_from(commits)?;
        if report.blocks() != reported || report.commits() != seal::verify::Compared::Commits(reported) {
            return Err(Failure::unequal("the blocks and the commits a clean wall checked", &(reported, seal::verify::Compared::Commits(reported)), &(report.blocks(), report.commits())));
        }
        let head = scene.published(13).await?;
        exactly("a clean wall against its own published head", &scene.verify(&head).await?, &[])?;
        // The chain is unbroken: each block's previous is the head before it, read as the stored rows give them.
        let mut numbers: Vec<i64> = Vec::new();
        let stored: Vec<BlockRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        for row in &stored {
            numbers.push(row.sequence());
        }
        numbers.sort_unstable();
        if numbers == (1..=scene.place(13)?).collect::<Vec<i64>>() { Ok(()) } else { Err(Failure::unequal("the numbers of the blocks, with no gap", &(1..=scene.place(13)?), &numbers)) }
    })
}

#[test]
fn audited_a_refusal_is_sealed_as_a_commit_that_holds_its_trigger_and_transaction_only() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        let ninth = scene.place(9)?;
        let refused = blocks.iter().filter(|block| block.sequence() == ninth).flat_map(|block| block.entries().keys().map(|sealed| sealed.clone().name().to_owned()).collect::<Vec<String>>());
        let mut names: Vec<String> = refused.collect();
        names.sort();
        // A refusal is a transaction of an act (founder-rulings.md#transaction, answer 2): its commit also holds the act's node and
        // its row (the act node's members are derived, so no membership row), its action, and no version, since it moves nothing. The node's own version and its current row
        // are sealed with the node (founder-rulings.md#no-sql-and-strict-code: "everything must be typed sealed and hased"); a
        // refusal has no fact, declaration, start or measure, so no table of those is in the commit.
        if names == ["act_nodes", "actions", "commands", "node_current", "node_versions", "nodes", "transactions", "triggers"] {
            Ok(())
        } else {
            Err(Failure::unequal("the tables the refused commit 5 sealed", "its trigger, node, act node row, action, command and transaction", &names))
        }
    })
}

#[test]
fn audited_a_row_changed_outside_the_engine_is_named_as_that_commits_table() -> Result<(), Failure> {
    run(async {
        // A transaction's reason changed: the transaction no longer recomputes to its leaf.
        let scene = built().await?;
        let forged = Cell::Text(String::from("forged")).value();
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(TransactionColumn::Table)
                    .value(TransactionColumn::Reason, Expr::val(forged))
                    .and_where(Expr::col(TransactionColumn::Id).eq(id_is(scene.commit(3)?))),
            )
            .await?;
        exactly(
            "a reason changed",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::RowChanged { commit: seq(scene.place(3)?)?, table: SealTable::Transactions }],
        )?;

        // A fact's value changed: the version that recorded it no longer recomputes.
        let scene = built().await?;
        let (a, _b, _c) = scene.units;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(FactColumn::Table)
                    .value(FactColumn::Value, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
                    .and_where(Expr::col(FactColumn::Tx).eq(id_is(scene.commit(8)?)))
                    .and_where(Expr::col(FactColumn::Unit).eq(id_is(a))),
            )
            .await?;
        exactly(
            "a fact changed",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::RowChanged { commit: seq(scene.place(8)?)?, table: SealTable::UnitVersions }],
        )?;

        // A holding's amount changed: the same version no longer recomputes.
        let scene = built().await?;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(HoldingColumn::Table)
                    .value(HoldingColumn::Amount, Expr::val(Cell::Int(1_000).value()))
                    .and_where(Expr::col(HoldingColumn::Tx).eq(id_is(scene.commit(6)?))),
            )
            .await?;
        exactly(
            "a holding changed",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::RowChanged { commit: seq(scene.place(6)?)?, table: SealTable::UnitVersions }],
        )?;

        // A leaf column rewritten on its own: the row no longer recomputes to the leaf it states.
        let scene = built().await?;
        let (_a, _b, c) = scene.units;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(VersionColumn::Table)
                    .value(VersionColumn::Leaf, Expr::val(Cell::Bytes(vec![9; 32]).value()))
                    .and_where(Expr::col(VersionColumn::Unit).eq(id_is(c)))
                    .and_where(Expr::col(VersionColumn::Tx).eq(id_is(scene.commit(13)?))),
            )
            .await?;
        exactly(
            "a leaf rewritten",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::RowChanged { commit: seq(scene.place(13)?)?, table: SealTable::UnitVersions }],
        )
    })
}

#[test]
fn audited_a_row_removed_outside_the_engine_is_named_as_that_commits_table() -> Result<(), Failure> {
    run(async {
        // A unit's version removed: its commit holds fewer versions than its block counts. The later version of the unit
        // (commit 6) cannot be recomputed without it, so it is named unverifiable beside the missing one. The fact rows of the
        // removed version are left, and no version names them: they are named orphaned by the unit they carry
        // (founder-rulings.md#hash-and-seal: "a row no commit names is named and never read").
        let scene = built().await?;
        let (_a, b, _c) = scene.units;
        scene
            .tamper()
            .await?
            .delete(
                Query::delete()
                    .from_table(VersionColumn::Table)
                    .and_where(Expr::col(VersionColumn::Unit).eq(id_is(b)))
                    .and_where(Expr::col(VersionColumn::Tx).eq(id_is(scene.commit(7)?))),
            )
            .await?;
        exactly(
            "a version removed",
            &scene.verify(&Publication::Nothing).await?,
            &[
                Finding::<Refusal>::RowRemoved { commit: seq(scene.place(7)?)?, table: SealTable::UnitVersions },
                Finding::<Refusal>::RowUnverifiable { commit: seq(scene.place(10)?)?, table: SealTable::UnitVersions },
                Finding::<Refusal>::RowOrphaned { table: SealTable::UnitVersions, key: b },
            ],
        )?;

        // The only version of a commit removed: its table is gone from what the rows give, and the fact row of the unit it made is named orphaned.
        let scene = built().await?;
        let versions: Vec<record::state::VersionRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, VersionColumn::Table).await?;
        let eighth = scene.commit(8)?;
        let made: Vec<Uuid> = versions.iter().filter(|version| version.tx() == eighth).map(record::state::VersionRow::unit).collect();
        scene
            .tamper()
            .await?
            .delete(Query::delete().from_table(VersionColumn::Table).and_where(Expr::col(VersionColumn::Tx).eq(id_is(scene.commit(8)?))))
            .await?;
        let mut want = vec![Finding::<Refusal>::RowRemoved { commit: seq(scene.place(8)?)?, table: SealTable::UnitVersions }];
        want.extend(made.into_iter().map(|key| Finding::<Refusal>::RowOrphaned { table: SealTable::UnitVersions, key }));
        exactly("the only version of a commit removed", &scene.verify(&Publication::Nothing).await?, &want)?;

        // A path removed: the paths left are not the paths the transaction's leaf hashes, so the transaction row is named changed by its hash mismatch, and the version of the unit whose leaf took that transaction in is named changed with it (founder-rulings.md#the-test: "a removed path is named by its hash mismatch").
        let scene = built().await?;
        scene
            .tamper()
            .await?
            .delete(
                Query::delete()
                    .from_table(PathColumn::Table)
                    .and_where(Expr::col(PathColumn::Transaction).eq(id_is(scene.commit(7)?)))
                    .and_where(Expr::col(PathColumn::Line).eq(Expr::val(Cell::Int(2).value()))),
            )
            .await?;
        exactly(
            "a path removed",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::RowChanged { commit: seq(scene.place(7)?)?, table: SealTable::Transactions }, Finding::<Refusal>::RowChanged { commit: seq(scene.place(7)?)?, table: SealTable::UnitVersions }],
        )?;

        // A fact removed: the version that recorded it no longer recomputes.
        let scene = built().await?;
        scene
            .tamper()
            .await?
            .delete(Query::delete().from_table(FactColumn::Table).and_where(Expr::col(FactColumn::Tx).eq(id_is(scene.commit(8)?))))
            .await?;
        exactly(
            "a fact removed",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::RowChanged { commit: seq(scene.place(8)?)?, table: SealTable::UnitVersions }],
        )
    })
}

#[test]
fn audited_a_block_removed_from_the_chain_is_named_with_its_number() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        scene.tamper().await?.remove_block(scene.wall(), scene.place(4)?).await?;
        exactly(
            "block 4 removed",
            &scene.verify(&Publication::Nothing).await?,
            &[Finding::<Refusal>::BlockRemoved { from: seq(scene.place(4)?)?, to: seq(scene.place(4)?)? }, Finding::<Refusal>::TransactionNotSealed { transaction: scene.commit(4)? }],
        )?;

        let scene = built().await?;
        let tamper = scene.tamper().await?;
        tamper.remove_block(scene.wall(), scene.place(3)?).await?;
        tamper.remove_block(scene.wall(), scene.place(4)?).await?;
        let mut unsealed = vec![scene.commit(3)?, scene.commit(4)?];
        unsealed.sort();
        let mut want = vec![Finding::<Refusal>::BlockRemoved { from: seq(scene.place(3)?)?, to: seq(scene.place(4)?)? }];
        want.extend(unsealed.into_iter().map(|transaction| Finding::<Refusal>::TransactionNotSealed { transaction }));
        exactly("blocks 3 and 4 removed", &scene.verify(&Publication::Nothing).await?, &want)
    })
}

#[test]
fn audited_a_block_changed_in_place_is_named_with_its_number() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(BlockColumn::Table)
                    .value(BlockColumn::Root(SealTable::Transactions), Expr::val(Cell::Bytes(vec![7; 32]).value()))
                    .and_where(Expr::col(BlockColumn::Sequence).eq(Expr::val(Cell::Int(scene.place(6)?).value()))),
            )
            .await?;
        let report = scene.verify(&Publication::Nothing).await?;
        let named: Vec<&Finding<Refusal>> = report.findings().iter().filter(|finding| matches!(finding, Finding::<Refusal>::BlockChanged { .. })).collect();
        if named == [&Finding::<Refusal>::BlockChanged { sequence: seq(scene.place(6)?)? }] {
            Ok(())
        } else {
            Err(Failure::unequal("the findings of block 6 changed in place", "BlockChanged of block 6 once", report.findings()))
        }
    })
}

/// The wall's root of each commit is in its block and so in the head the sealer signs (design.md 4.6): the good case is the
/// clean wall, whose verification recomputes every commit's root from the units' hashes and names none; the refusal is a root
/// changed in a block, which no longer fits the head, so the block is named changed.
#[test]
fn audited_a_wall_root_changed_in_a_block_is_named_with_its_number_and_a_clean_wall_names_no_root() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let clean = scene.verify(&Publication::Nothing).await?;
        if clean.findings().iter().any(|finding| matches!(finding, Finding::<Refusal>::WallRootChanged { .. })) {
            return Err(Failure::unequal("the findings of a clean wall", "no wall root", clean.findings()));
        }
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(BlockColumn::Table)
                    .value(BlockColumn::WallRoot, Expr::val(Cell::Bytes(vec![7; 32]).value()))
                    .and_where(Expr::col(BlockColumn::Sequence).eq(Expr::val(Cell::Int(scene.place(6)?).value()))),
            )
            .await?;
        let report = scene.verify(&Publication::Nothing).await?;
        let named: Vec<&Finding<Refusal>> = report.findings().iter().filter(|finding| matches!(finding, Finding::<Refusal>::BlockChanged { .. })).collect();
        if named == [&Finding::<Refusal>::BlockChanged { sequence: seq(scene.place(6)?)? }] {
            Ok(())
        } else {
            Err(Failure::unequal("the findings of block 6's wall root changed", "BlockChanged of block 6 once", report.findings()))
        }
    })
}

#[test]
fn audited_a_tail_cut_is_named_by_the_published_head_and_its_commit_is_not_sealed_without_one() -> Result<(), Failure> {
    run(async {
        // The last block removed, its rows left: against the published head the tail is named; with or without one, its
        // transaction is named not sealed by its id, since no block numbers it.
        let scene = built().await?;
        let head = scene.published(13).await?;
        scene.tamper().await?.remove_block(scene.wall(), scene.place(13)?).await?;
        let eight = scene.commit(13)?;
        exactly(
            "the tail block cut, head published",
            &scene.verify(&head).await?,
            &[Finding::<Refusal>::TailRemoved { from: seq(scene.place(13)?)?, to: seq(scene.place(13)?)? }, Finding::<Refusal>::TransactionNotSealed { transaction: eight }],
        )?;
        exactly("the tail block cut, nothing published", &scene.verify(&Publication::Nothing).await?, &[Finding::<Refusal>::TransactionNotSealed { transaction: eight }])?;

        // The last commit removed whole, block and rows: only a head out of the database's reach shows it. Its trigger, action
        // and node rows are left, and no transaction names them, so each is named orphaned by the key it carries
        // (founder-rulings.md#hash-and-seal: "a row no commit names is named and never read").
        let scene = built().await?;
        let head = scene.published(13).await?;
        let tx = scene.commit(13)?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
        let tamper = scene.tamper().await?;
        tamper.remove_block(scene.wall(), scene.place(13)?).await?;
        tamper
            .delete(Query::delete().from_table(VersionColumn::Table).and_where(Expr::col(VersionColumn::Tx).eq(id_is(tx))))
            .await?;
        tamper
            .delete(Query::delete().from_table(HoldingColumn::Table).and_where(Expr::col(HoldingColumn::Tx).eq(id_is(tx))))
            .await?;
        tamper
            .delete(Query::delete().from_table(store::action::node::Column::Table).and_where(Expr::col(store::action::node::Column::Transaction).eq(id_is(tx))))
            .await?;
        tamper
            .delete(Query::delete().from_table(engine::wall_path::PathColumn::Table).and_where(Expr::col(engine::wall_path::PathColumn::Tx).eq(id_is(tx))))
            .await?;
        tamper
            .delete(Query::delete().from_table(PathColumn::Table).and_where(Expr::col(PathColumn::Transaction).eq(id_is(tx))))
            .await?;
        tamper
            .delete(Query::delete().from_table(engine::recorded::row::CommandColumn::Table).and_where(Expr::col(engine::recorded::row::CommandColumn::Tx).eq(id_is(tx))))
            .await?;
        tamper
            .delete(Query::delete().from_table(TransactionColumn::Table).and_where(Expr::col(TransactionColumn::Id).eq(id_is(tx))))
            .await?;
        exactly(
            "the last commit removed whole, head published",
            &scene.verify(&head).await?,
            &[
                Finding::<Refusal>::TailRemoved { from: seq(scene.place(13)?)?, to: seq(scene.place(13)?)? },
                Finding::<Refusal>::RowOrphaned { table: SealTable::Actions, key: tx },
                Finding::<Refusal>::RowOrphaned { table: SealTable::NodeCurrent, key: tx },
                Finding::<Refusal>::RowOrphaned { table: SealTable::NodeVersions, key: tx },
                Finding::<Refusal>::RowOrphaned { table: SealTable::Triggers, key: trigger },
            ],
        )
    })
}

#[test]
fn deterministic_the_same_commands_in_the_same_order_give_the_same_heads_and_reverse_order_does_not() -> Result<(), Failure> {
    run(async {
        async fn heads(lane: &Lane, writer: &Writer, list: &[Command]) -> Result<(Vec<Outcome>, Vec<[u8; 32]>), Failure> {
            let mut outcomes = Vec::new();
            for command in list {
                outcomes.push(writer.apply(command.clone()).await?);
            }
            let mut stored: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, writer, BlockColumn::Table).await?;
            stored.sort_by_key(BlockRow::sequence);
            Ok((outcomes, stored.iter().map(BlockRow::head).collect()))
        }

        /// The heads on a second database, under the first one's key service, of the wall `by` records, its writer founded again on `clock`.
        async fn replayed(first: &Lane, world: &World, by: &Header<engine::cause::Cause, base::mark::Read>, list: &[Command], clock: Clock) -> Result<(Vec<Outcome>, Vec<[u8; 32]>), Failure> {
            let lane = first.sharing().await?;
            let writer = lane.refound(world, by, clock).await?;
            heads(&lane, &writer, list).await
        }

        let mut world = World::mounting();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let Scripted { list, units: _ } = commands(&world).await?;
        let (outcomes, first) = heads(&lane, &writer, &list).await?;
        let by = recorded(&lane.walls, &writer).await?;
        let mut every = vec![world.founded()?];
        every.extend(outcomes.clone());
        let times: Result<Vec<_>, Failure> = every
            .iter()
            .map(|outcome| match outcome {
                Outcome::Applied(_done) => Ok(outcome.clone()),
                Outcome::Refused(_done) => Ok(outcome.clone()),
                Outcome::Repeated(_done) => Ok(outcome.clone()),
                Outcome::Unproven(refusal) => Err(Failure::from(refusal.clone()).within("an unproven trigger")),
            })
            .collect();
        let times = times?;
        let (_again, second) = replayed(&lane, &world, &by, &list, Clock::Replay(times.clone())).await?;
        let heads = list.len().checked_add(1).ok_or(Failure::overflow("a count of heads"))?;
        if first != second || first.len() != heads {
            return Err(Failure::unequal("the count of heads and the heads replayed in commit order", &(heads, &first), &(second.len(), &second)));
        }
        let mut reversed = list.clone();
        reversed.reverse();
        let (_backwards, other) = replayed(&lane, &world, &by, &reversed, Clock::Replay(times)).await?;
        if other.last() != first.last() && other != first {
            Ok(())
        } else {
            Err(Failure::unequal("the heads of the reverse order, so the seal sees order", "others than the forward order's", &other))
        }
    })
}

#[test]
fn atomic_a_failed_command_writes_no_block_and_the_chain_goes_on_with_no_gap() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let blocks = count(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        // A transaction id the scene used: the command's own rows are written and then the database refuses one.
        let taken = scene.list.first().ok_or_else(|| Failure::missing("commit 1", "the scene"))?;
        let again = scene.world.valued_starting(World::sides(true, true))?;
        let reused = Command::beside(taken, scene.world.received()?, String::from("again"), Vec::new())?.starting(again);
        match scene.writer.apply(reused).await {
            Err(Refusal::UniqueViolation(found)) if found == Refusal::state("23505")? => {}
            other => return Err(Failure::unrefused(&Refusal::UniqueViolation(Refusal::state("23505")?), &other).within("a transaction id used twice")),
        }
        let left = count(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        if left != blocks {
            return Err(Failure::unequal("the blocks after a failed command", &blocks, &left));
        }
        // A trigger not proven is not a commit: no block either.
        let forged = Command::new(
            scene.world.received_with(scene.world.forged_key()?)?,
            String::from("forged"),
            Vec::new(),
        )?;
        match scene.writer.apply(forged).await {
            Ok(Outcome::Unproven(_)) => {}
            other => return Err(Failure::unequal("a forged trigger", "unproven", &other)),
        }
        let left = count(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        if left != blocks {
            return Err(Failure::unequal("the blocks after an unproven trigger", &blocks, &left));
        }
        // The next command is the thirteenth commit, sealed right after the twelfth, and the whole wall verifies clean.
        let (a, _b, _c) = scene.units;
        ok(scene.writer.apply(scene.world.change(a, 1)?).await, "the command after the failures")?;
        let ninth = scene.block(14).await?;
        if ninth.sequence() != seq(scene.place(14)?)? {
            return Err(Failure::unequal("the number of the next block", &seq(scene.place(14)?)?, &ninth.sequence()));
        }
        exactly("the wall after failures and one more commit", &scene.verify(&Publication::Nothing).await?, &[])
    })
}

#[test]
fn atomic_a_failure_in_the_seal_step_takes_the_commands_rows_with_it() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        let before = image(&scene.lane.walls, &scene.writer).await?;
        let blocks = count(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        // A block column is gone: the command's rows are written, and then its block row cannot be.
        let sql = Table::alter().table(BlockColumn::Table).drop_column(BlockColumn::Root(SealTable::Units)).build(PostgresQueryBuilder);
        let _dropped = sqlx::query(engine::store::Prepared::checked(sql)).execute(&scene.tamper().await?.pool).await?;
        let (a, _b, _c) = scene.units;
        let state = Refusal::state("42703")?;
        match scene.writer.apply(scene.world.change(a, 1)?).await {
            Err(Refusal::DatabaseOther(found)) if found == state => {}
            other => return Err(Failure::unrefused(&Refusal::DatabaseOther(state), &other).within("a seal step that fails")),
        }
        let after = image(&scene.lane.walls, &scene.writer).await?;
        if before != after {
            return Err(Failure::unequal("the rows after a command whose seal failed", &before, &after));
        }
        let left = count(&scene.lane.walls, &scene.writer, BlockColumn::Table).await?;
        if left == blocks { Ok(()) } else { Err(Failure::unequal("the blocks after a command whose seal failed", &blocks, &left)) }
    })
}

#[test]
fn correct_a_writer_opening_a_wall_resumes_the_chain_from_its_last_block() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        // A wall just founded holds one block, its founding act's, and no wall holds none (design.md E2: no act is exempt, the
        // founding act included; it is the wall's first block).
        let mut other = World::mounting();
        let founded = scene.lane.found(&mut other, Clock::System).await?;
        let first = scene.lane.walls.last_of(&founded).await?;
        match first {
            Last::Sealed { sequence, .. } if sequence == seq(scene.place(1)?)? => {}
            Last::Sealed { sequence, .. } => return Err(Failure::unequal("the last block of a founded wall", &seq(scene.place(1)?)?, &sequence)),
            Last::Nothing => return Err(Failure::missing("block", "a founded wall")),
        }
        // A wall with eight reads its last block's number and head.
        let stored = scene.block(13).await?;
        match scene.lane.walls.last_of(&scene.writer).await? {
            Last::Sealed { sequence, head } if sequence == stored.sequence() && head == stored.head() => {}
            Last::Sealed { sequence, head } => {
                return Err(Failure::unequal("the last block of the wall and its head", &(stored.sequence(), stored.head()), &(sequence, head)));
            }
            Last::Nothing => return Err(Failure::missing("last block", "a wall with thirteen commits")),
        }
        // A second engine over the same database opens the wall: its writer continues the chain with no gap.
        let service: Arc<dyn engine::keys::KeyService> = scene.lane.keys.clone();
        let walls = Walls::connect(&scene.url, 8, service, crate::common::unsigned()).await?;
        let resumed = walls.open(&recorded(&scene.lane.walls, &scene.writer).await?, Clock::System).await?;
        let (a, _b, _c) = scene.units;
        ok(resumed.apply(scene.world.change(a, 2)?).await, "a command of the resumed writer")?;
        let ninth = scene.block(14).await?;
        if ninth.sequence() != seq(scene.place(14)?)? {
            return Err(Failure::unequal("the number of the resumed writer's block", &seq(scene.place(14)?)?, &ninth.sequence()));
        }
        exactly("the chain across the resumed writer", &scene.verify(&Publication::Nothing).await?, &[])
    })
}

// ---- every stored table is sealed: a row changed or added outside the engine is named with exactly its commit ----
//
// A tampering is the one place a test changes a stored row, to prove the seal finds it: the statements are built by
// sea-query and run as a superuser outside the engine (founder-rulings.md#no-sql-and-strict-code: "everything must be typed
// sealed and hased"). A table the engine never fills in these scenes (the facts of a trigger, an action or a transaction, the
// ends of a declaration) gets a row added, which the seal names as an added row.

impl Tamper {
    async fn insert(&self, statement: &mut sea_query::InsertStatement) -> Result<(), Failure> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        self.run(sql, values.0).await
    }
}

fn cell(cell: Cell) -> sea_query::SimpleExpr {
    Expr::val(cell.value())
}

/// The report names `table` at commit `commit` as `want` says, and every finding of it is at that commit and no other.
fn named_only_at(what: &str, report: &Report<Refusal>, commit: i64, want: fn(i64, SealTable) -> Finding<Refusal>, table: SealTable) -> Result<(), Failure> {
    if !report.findings().contains(&want(commit, table.clone())) {
        return Err(Failure::unequal("the findings, the table of the commit among them", &want(commit, table), report.findings()).within(what));
    }
    if report.findings().iter().any(|finding| finding.at() != seal::verify::At::Commit(commit)) {
        return Err(Failure::unequal("the commit every finding names", &commit, report.findings()).within(what));
    }
    Ok(())
}

fn changed_row(commit: i64, table: SealTable) -> Finding<Refusal> {
    Finding::<Refusal>::RowChanged { commit, table }
}

fn removed_row(commit: i64, table: SealTable) -> Finding<Refusal> {
    Finding::<Refusal>::RowRemoved { commit, table }
}

fn added_row(commit: i64, table: SealTable) -> Finding<Refusal> {
    Finding::<Refusal>::RowAdded { commit, table }
}

/// The scene of eight commits, checked clean before the tampering.
async fn clean_scene(what: &str) -> Result<Scene, Failure> {
    let scene = built().await?;
    exactly(what, &scene.verify(&Publication::Nothing).await?, &[])?;
    Ok(scene)
}

impl Scene {
    /// The node commit `number` begins.
    async fn node_of(&self, number: usize) -> Result<Uuid, Failure> {
        let tx = self.commit(number)?;
        let versions: Vec<NodeVersionRow<base::mark::Read>> = rows(&self.lane.walls, &self.writer, NodeVersionColumn::Table).await?;
        versions.iter().find(|row| row.tx() == tx).map(NodeVersionRow::node).ok_or_else(|| Failure::missing("node the commit began", &number))
    }

    /// The trigger of commit `number`.
    async fn trigger_of(&self, number: usize) -> Result<Uuid, Failure> {
        let tx = self.commit(number)?;
        let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&self.lane.walls, &self.writer, TransactionColumn::Table).await?;
        headers.iter().find(|header| header.id() == tx).map(Header::<engine::cause::Cause, _>::trigger).ok_or_else(|| Failure::missing("transaction of the commit", &number))
    }

    /// The action of commit `number`.
    async fn action_of(&self, number: usize) -> Result<Uuid, Failure> {
        let tx = self.commit(number)?;
        let act_nodes: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = rows(&self.lane.walls, &self.writer, store::action::node::Column::Table).await?;
        let actions: Vec<action::Row<base::mark::Read>> = rows(&self.lane.walls, &self.writer, store::action::Column::Table).await?;
        actions
            .iter()
            .find(|action| act_nodes.iter().any(|act| act.transaction() == tx && act.node() == action.node()))
            .map(action::Row::id)
            .ok_or_else(|| Failure::missing("action of the commit", &number))
    }
}

/// A yes or no a fact of any holder states, as its row stores it: the type's number and the value's bytes.
fn stated_fact() -> (Cell, Cell) {
    let value = FactValue::yes_no(true);
    (Cell::Int(value.fact_type().number()), Cell::Bytes(value.encode()))
}

#[test]
fn audited_a_declaration_a_measure_and_a_start_changed_outside_the_engine_are_named_with_their_commit() -> Result<(), Failure> {
    run(async {
        let scene = clean_scene("the wall before the tampering").await?;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(FactDeclarationColumn::Table)
                    .value(FactDeclarationColumn::Required, cell(Cell::Int(Need::Required.number())))
                    .and_where(Expr::col(FactDeclarationColumn::Tx).eq(id_is(scene.commit(1)?))),
            )
            .await?;
        named_only_at("a declaration made required", &scene.verify(&Publication::Nothing).await?, scene.place(1)?, changed_row, SealTable::FactDeclarations)?;

        let scene = clean_scene("the wall before the tampering").await?;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(MeasureColumn::Table)
                    .value(MeasureColumn::Line, cell(Cell::Int(2)))
                    .and_where(Expr::col(MeasureColumn::Tx).eq(id_is(scene.commit(2)?))),
            )
            .await?;
        named_only_at("a measure moved to another line", &scene.verify(&Publication::Nothing).await?, scene.place(2)?, changed_row, SealTable::Measures)?;

        let scene = clean_scene("the wall before the tampering").await?;
        let (a, _b, _c) = scene.units;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(StartColumn::Table)
                    .value(StartColumn::Owe, cell(Cell::Int(record::value::Permit::Allowed.number())))
                    .and_where(Expr::col(StartColumn::Unit).eq(id_is(a))),
            )
            .await?;
        named_only_at("a unit allowed to owe", &scene.verify(&Publication::Nothing).await?, scene.place(4)?, changed_row, SealTable::Units)
    })
}

#[test]
fn audited_a_node_version_changed_and_a_node_current_row_removed_outside_the_engine_are_named_with_their_commit() -> Result<(), Failure> {
    run(async {
        // A version's time changed: the version table and the node it begins no longer recompute.
        let scene = clean_scene("the wall before the tampering").await?;
        let node = scene.node_of(3).await?;
        let versions: Vec<NodeVersionRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, NodeVersionColumn::Table).await?;
        let version = versions.iter().find(|row| row.node() == node).ok_or_else(|| Failure::missing("version of the node", &node))?;
        let later = version.time().checked_add(1).ok_or(Failure::overflow("a time one later"))?;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(NodeVersionColumn::Table)
                    .value(NodeVersionColumn::Time, cell(Cell::Int(later)))
                    .and_where(Expr::col(NodeVersionColumn::Node).eq(id_is(node))),
            )
            .await?;
        named_only_at("a node version's time", &scene.verify(&Publication::Nothing).await?, scene.place(3)?, changed_row, SealTable::NodeVersions)?;

        // A current row rewritten: it no longer is the row its node's last version makes, and the seal names it.
        let scene = clean_scene("the wall before the tampering").await?;
        let currents: Vec<NodeCurrent<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, NodeCurrentColumn::Table).await?;
        let versions: Vec<NodeVersionRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, NodeVersionColumn::Table).await?;
        for current in &currents {
            let last = versions
                .iter()
                .filter(|row| row.node() == current.node())
                .max_by_key(|row| row.version())
                .ok_or_else(|| Failure::missing("version of the node", &current.node()))?;
            if !current.is_of(last) {
                return Err(Failure::unequal("the current row of a node of an honest wall, its last version", last, &current));
            }
        }
        // The database already holds the key of a current row to a version with its own leaf, so a current row cannot be made to
        // disagree with the version it names: it is removed, and the seal names the removal.
        let node = scene.node_of(3).await?;
        scene
            .tamper()
            .await?
            .delete(Query::delete().from_table(NodeCurrentColumn::Table).and_where(Expr::col(NodeCurrentColumn::Node).eq(id_is(node))))
            .await?;
        let after: Vec<NodeCurrent<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, NodeCurrentColumn::Table).await?;
        if after.iter().any(|current| current.node() == node) {
            return Err(Failure::unequal("the current rows after the removal", "none of the node", &after).within(&node));
        }
        named_only_at("a current row removed", &scene.verify(&Publication::Nothing).await?, scene.place(3)?, removed_row, SealTable::NodeCurrent)
    })
}

#[test]
fn audited_a_fact_added_to_a_trigger_an_action_or_a_transaction_outside_the_engine_is_named_with_its_commit() -> Result<(), Failure> {
    run(async {
        let (fact_type, value) = stated_fact();
        let attribute = Cell::Id(id::issue());

        let scene = clean_scene("the wall before the tampering").await?;
        scene
            .tamper()
            .await?
            .insert(
                Query::insert()
                    .into_table(TriggerFactColumn::Table)
                    .columns([
                        TriggerFactColumn::Wall,
                        TriggerFactColumn::Trigger,
                        TriggerFactColumn::Attribute,
                        TriggerFactColumn::FactType,
                        TriggerFactColumn::Value,
                    ].map(sea_query::IntoIden::into_iden).into_iter().chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]))
                    .values([
                        cell(Cell::Id(scene.wall())),
                        cell(Cell::Id(scene.trigger_of(4).await?)),
                        cell(attribute.clone()),
                        cell(fact_type.clone()),
                        cell(value.clone()),
                    cell(Cell::Leaf([0; 32]))])
                    .map_err(|_mismatch| base::refusal::Refusal::StatementMismatch)?,
            )
            .await?;
        named_only_at("a trigger fact added", &scene.verify(&Publication::Nothing).await?, scene.place(4)?, added_row, SealTable::TriggerFacts)?;

        let scene = clean_scene("the wall before the tampering").await?;
        scene
            .tamper()
            .await?
            .insert(
                Query::insert()
                    .into_table(ActionFactColumn::Table)
                    .columns([
                        ActionFactColumn::Wall,
                        ActionFactColumn::Action,
                        ActionFactColumn::Attribute,
                        ActionFactColumn::FactType,
                        ActionFactColumn::Value,
                    ].map(sea_query::IntoIden::into_iden).into_iter().chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]))
                    .values([
                        cell(Cell::Id(scene.wall())),
                        cell(Cell::Id(scene.action_of(5).await?)),
                        cell(attribute.clone()),
                        cell(fact_type.clone()),
                        cell(value.clone()),
                    cell(Cell::Leaf([0; 32]))])
                    .map_err(|_mismatch| base::refusal::Refusal::StatementMismatch)?,
            )
            .await?;
        named_only_at("an action fact added", &scene.verify(&Publication::Nothing).await?, scene.place(5)?, added_row, SealTable::ActionFacts)?;

        let scene = clean_scene("the wall before the tampering").await?;
        scene
            .tamper()
            .await?
            .insert(
                Query::insert()
                    .into_table(TransactionFactColumn::Table)
                    .columns([
                        TransactionFactColumn::Wall,
                        TransactionFactColumn::Transaction,
                        TransactionFactColumn::Attribute,
                        TransactionFactColumn::FactType,
                        TransactionFactColumn::Value,
                    ].map(sea_query::IntoIden::into_iden).into_iter().chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]))
                    .values([
                        cell(Cell::Id(scene.wall())),
                        cell(Cell::Id(scene.commit(6)?)),
                        cell(attribute),
                        cell(fact_type),
                        cell(value),
                    cell(Cell::Leaf([0; 32]))])
                    .map_err(|_mismatch| base::refusal::Refusal::StatementMismatch)?,
            )
            .await?;
        named_only_at("a transaction fact added", &scene.verify(&Publication::Nothing).await?, scene.place(6)?, added_row, SealTable::TransactionFacts)
    })
}

#[test]
fn audited_an_end_added_to_a_fact_declaration_or_a_measure_outside_the_engine_is_named_with_its_commit() -> Result<(), Failure> {
    run(async {
        for (ends, sealed) in [(Ends::Fact, SealTable::FactDeclarationEnds), (Ends::Measure, SealTable::MeasureEnds)] {
            let scene = clean_scene("the wall before the tampering").await?;
            // The attribute is declared by the founding act and the measure by the first command: the commit each end names.
            let declared = match ends {
                Ends::Fact => 1,
                Ends::Measure => 2,
            };
            scene
                .tamper()
                .await?
                .insert(
                    Query::insert()
                        .into_table(ends)
                        .columns([EndColumn::Wall, EndColumn::Tx, EndColumn::Line, EndColumn::EndsTx, EndColumn::EndsLine].map(sea_query::IntoIden::into_iden).into_iter().chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]))
                        .values([
                            cell(Cell::Id(scene.wall())),
                            cell(Cell::Id(scene.commit(3)?)),
                            cell(Cell::Int(1)),
                            cell(Cell::Id(scene.commit(declared)?)),
                            cell(Cell::Int(1)),
                        cell(Cell::Leaf([0; 32]))])
                        .map_err(|_mismatch| base::refusal::Refusal::StatementMismatch)?,
                )
                .await?;
            named_only_at(sealed.clone().name(),&scene.verify(&Publication::Nothing).await?, scene.place(3)?, added_row, sealed)?;
        }
        Ok(())
    })
}

#[test]
fn audited_a_node_fact_changed_outside_the_engine_is_named_with_its_commit() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let lane = crate::common::lane_of(8).await?;
        let url = lane.url.clone();
        let writer = lane.found(&mut world, Clock::System).await?;
        world.wall = writer.wall();
        let attribute = attribute::issue();
        let limits = StatedLimits::yes_no(0, 1);
        let declaration = FactDeclaration::parse(&attribute.to_string(), &limits)?;
        let opened = world.founded()?;
        let declared = writer.apply(world.bootstrap()?.declaring(Declare::Fact(declaration.clone()))).await?;
        if !matches!(declared, Outcome::Applied(_)) {
            return Err(Failure::unequal("the first command", "applied", &declared));
        }
        let mut moved = Vec::new();
        for moving in world.moves_to_valued_kinds().await? {
            let outcome = writer.apply(moving).await?;
            if !matches!(outcome, Outcome::Applied(_)) {
                return Err(Failure::unequal("a move to a kind of a unit that holds value", "applied", &outcome));
            }
            moved.push(tx_of(&outcome)?);
        }
        let approval = declaration.approve(Decision::Approved)?;
        let start = world.valued_start(World::sides(true, true))?.stating(world.active()?);
        let command = world.starts(&start)?.stating(Ask::from(approval));
        let approved = writer.apply(command).await?;
        if !matches!(approved, Outcome::Applied(_)) {
            return Err(Failure::unequal("the start that carries the approval", "applied", &approved));
        }
        let count = i64::try_from(moved.len())?;
        let mut transactions = vec![tx_of(&opened)?, tx_of(&declared)?];
        transactions.extend(moved);
        transactions.push(tx_of(&approved)?);
        let scene = Scene { world, lane, writer, url, transactions, units: (id::issue(), id::issue(), id::issue()), list: Vec::new(), moves: count };
        exactly("the wall before the tampering", &scene.verify(&Publication::Nothing).await?, &[])?;
        scene
            .tamper()
            .await?
            .update(
                Query::update()
                    .table(NodeFactColumn::Table)
                    .value(NodeFactColumn::Value, cell(Cell::Bytes(FactValue::yes_no(false).encode())))
                    .and_where(Expr::col(NodeFactColumn::Node).eq(id_is(scene.node_of(3).await?))),
            )
            .await?;
        named_only_at("an approval turned to a rejection", &scene.verify(&Publication::Nothing).await?, scene.place(3)?, changed_row, SealTable::NodeFacts)
    })
}
