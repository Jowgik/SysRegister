//! The seal recomputes holdings from paths (design.md, principle 4 and sections 5 and 6). A wall that moved value verifies
//! clean; a stored holding row that is not the one the transaction's paths make is named changed even when the version's own
//! leaf still holds, because the seal derives the holding from the paths and never takes the stored row for it; a path changed
//! in place is named in the transaction and in the versions that hold what it made.

use crate::common::{path, ValueWorld, Lane, World, applied, one, run};
use base::id::Uuid;
use support::failure::Failure;
use store::record::value::HoldingColumn;
use store::stored::Cell;
use store::transaction::path::Column as PathColumn;
use engine::bind::Param;
use engine::writer::Writer;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use seal::sequence;
use seal::table::Table as SealTable;
use sqlx::postgres::PgPoolOptions;
use seal::verify::Finding;
use seal::verify::Report;

/// A wall of eight commits: the founding act, the declarations, the moves to the three kinds of the units, the starts of a and of b, and a
/// transfer of 5 from a to b (the last commit, `TRANSFER`).
/// The commit of the transfer: after the founding act, the declarations, a move to each kind, and the two starts.
const TRANSFER: i64 = 8;

struct Scene {
    lane: Lane,
    writer: Writer,
    transfer: Uuid,
}

async fn built() -> Result<Scene, Failure> {
    let mut world = World::new();
    let (lane, writer) = one(&mut world).await?;
    let (a, b) = (world.began(&writer, World::sides(true, true), "a").await?, world.began(&writer, World::sides(false, true), "b").await?);
    let done = applied(writer.apply(world.command("a transfer", vec![path(world.measure, 5, &a, &b)?])?).await, "a transfer")?;
    Ok(Scene { lane, writer, transfer: done.transaction() })
}

impl Scene {
    async fn verify(&self) -> Result<Report<engine::refusal::Refusal>, Failure> {
        Ok(self.lane.walls.verify(&self.writer, &Publication::Nothing).await?)
    }

    /// A statement run as a superuser, outside the engine; it must touch a row.
    async fn tamper(&self, statement: &mut sea_query::UpdateStatement) -> Result<(), Failure> {
        let pool = PgPoolOptions::new().max_connections(1).connect(&self.lane.url).await?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        if done.rows_affected() == 0 { Err(Failure::missing("row the tampering touched", &sql)) } else { Ok(()) }
    }
}

fn transfer_is(id: Uuid) -> sea_query::SimpleExpr {
    Expr::val(Cell::Id(id).value())
}

#[track_caller]
fn exactly(what: &str, report: &Report<engine::refusal::Refusal>, want: &[Finding<engine::refusal::Refusal>]) -> Result<(), Failure> {
    if report.findings() == want { Ok(()) } else { Err(Failure::unequal("the findings, exactly", want, report.findings()).within(what)) }
}

#[test]
fn value_a_wall_that_moved_value_verifies_clean() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        exactly("a clean wall", &scene.verify().await?, &[])
    })
}

#[test]
fn value_a_stored_holding_that_is_not_what_the_paths_make_is_named_changed_beside_the_clean_wall() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        exactly("before the tampering", &scene.verify().await?, &[])?;
        scene
            .tamper(
                Query::update()
                    .table(HoldingColumn::Table)
                    .value(HoldingColumn::Balance, Expr::val(Cell::Int(99).value()))
                    .and_where(Expr::col(HoldingColumn::Tx).eq(transfer_is(scene.transfer))),
            )
            .await?;
        exactly(
            "a holding balance changed in place",
            &scene.verify().await?,
            &[Finding::<engine::refusal::Refusal>::RowChanged { commit: sequence::parse(TRANSFER)?, table: SealTable::UnitVersions }],
        )
    })
}

#[test]
fn value_a_path_changed_in_place_is_named_in_the_transaction_and_in_the_holdings_it_made() -> Result<(), Failure> {
    run(async {
        let scene = built().await?;
        scene
            .tamper(
                Query::update()
                    .table(PathColumn::Table)
                    .value(PathColumn::Amount, Expr::val(Cell::Int(6).value()))
                    .and_where(Expr::col(PathColumn::Transaction).eq(transfer_is(scene.transfer))),
            )
            .await?;
        let commit = sequence::parse(TRANSFER)?;
        exactly(
            "a path amount changed in place",
            &scene.verify().await?,
            &[
                Finding::<engine::refusal::Refusal>::RowChanged { commit, table: SealTable::Transactions },
                Finding::<engine::refusal::Refusal>::RowChanged { commit, table: SealTable::UnitVersions },
            ],
        )
    })
}
