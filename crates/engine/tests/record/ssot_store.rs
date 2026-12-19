//! The record's rows through the unit's `Stored` contract, with no database: each row's cells read back as the row it was
//! made from (one source, no copy that can differ), each table has the columns its insert writes, and a stored value that
//! no parser accepts is refused, never replaced by another.

mod checked;
mod opened;
#[path = "../../../record/tests/common/mod.rs"]
mod common;
mod transacted;

use store::stored::Reads;
use base::blob;
use base::text;
use base::id as measure;
use base::id as attribute;
use common::{fine, want};
use record::fact::{FactRow, Statement};
use base::fact::{FactType, FactValue};
use record::line::Lines;
use record::refusal::Refusal;
use record::start::Start;
use record::state::{Last, VersionRow};
use record::value::{HoldingRow, Holdings, Permit, Sides};
use sea_query::Iden;
use std::collections::BTreeMap;
use base::id::{self};
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Kind, Lends, Stored};
use store::record::fact::FactColumn;
use base::time;
use transaction::Header;

// A row as the store would hand it back: each column with its cell; a text read takes a cell stated absent of any kind as absent.
use support::row::{LooseText, Row};

struct Rows {
    start: Start,
    fact: FactRow,
    holding: HoldingRow,
    version: VersionRow,
}

fn rows() -> Result<Rows, String> {
    let wall = id::issue();
    let (unit, tx) = (id::issue(), id::issue());
    let sides = Sides::declare(Permit::Allowed, Permit::Refused);
    let value = FactValue::text(fine("a text", text::parse("a name"))?).map_err(|r| format!("{r:?}"))?;
    let statement = Statement::assert(checked::checked(attribute::issue(), &value)?);
    let by = transacted::by(wall, tx, 0)?;
    let held = fine("holdings", opened::holdings(by.header(), unit, sides.clone(), measure::issue(), &[-4], &BTreeMap::new())?)?;
    let started = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[statement], &held) })?;
    let at = time::parse(7).map_err(|refusal| format!("a time refused: {refusal:?}"))?;
    let version = fine("version 1", { let hd = (transacted::by(wall, tx, at)?.header()).clone(); VersionRow::following(&Last::Never, started.changes(), hd.wall(), hd.id(), hd.time()).map(|made| made.row()) })?;
    let (start, changes) = started.into_parts();
    let (facts, holdings) = changes.into_rows();
    let fact = facts.into_iter().next().ok_or("the start made no fact")?;
    let holding = holdings.into_iter().next().ok_or("the start made no line")?;
    Ok(Rows { start, fact, holding, version })
}

fn read_back<L: Stored, R: Reads>(what: &str, row: &L) -> Result<(), String> {
    let stored = Row::<LooseText>::of(row)?;
    let read = R::read(&stored).map_err(|refusal| format!("{what}: its own cells were refused on reading: {refusal:?}"))?;
    let (read, row) = (read.cells().map_err(|refusal| format!("{refusal:?}"))?, row.cells().map_err(|refusal| format!("{refusal:?}"))?);
    if read == row { Ok(()) } else { Err(format!("{what}: read back as {read:?}, not {row:?}")) }
}

#[test]
fn ssot_every_row_reads_back_as_the_row_its_cells_were_made_from() -> Result<(), String> {
    let all = rows()?;
    read_back::<_, Start<base::mark::Read>>("the unit", &all.start)?;
    read_back::<_, FactRow<base::mark::Read>>("the fact", &all.fact)?;
    read_back::<_, HoldingRow<base::mark::Read>>("the holding", &all.holding)?;
    read_back::<_, VersionRow<base::mark::Read>>("the version", &all.version)
}

#[test]
fn ssot_every_fact_value_variant_reads_back_as_itself() -> Result<(), String> {
    let (wall, unit, tx) = (id::issue(), id::issue(), id::issue());
    let values = [
        FactValue::time(time::parse(42).map_err(|refusal| format!("{refusal:?}"))?).map_err(|r| format!("{r:?}"))?,
        FactValue::amount(fine("an amount", base::amount::parse_minor(-9))?).map_err(|r| format!("{r:?}"))?,
        FactValue::yes_no(true),
        FactValue::yes_no(false),
        FactValue::text(fine("a text", text::parse("zero is stated"))?).map_err(|r| format!("{r:?}"))?,
        FactValue::bytes(fine("bytes", blob::parse(&[0, 1, 255]))?).map_err(|r| format!("{r:?}"))?,
    ];
    let mut stated = vec![Statement::assert(checked::checked(attribute::issue(), &FactValue::yes_no(true))?)];
    for value in values {
        stated.push(Statement::retract(checked::checked(attribute::issue(), &value)?));
    }
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    let by = transacted::by(wall, tx, 0)?;
    let held = fine("holdings", opened::holdings(by.header(), unit, sides.clone(), measure::issue(), &[0], &BTreeMap::new())?)?;
    let started = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &stated, &held) })?;
    let (_start, changes) = started.into_parts();
    let (facts, _lines) = changes.into_rows();
    for fact in facts {
        read_back::<_, FactRow<base::mark::Read>>(&format!("the fact {:?}", fact.value().fact_type()), &fact)?;
    }
    Ok(())
}

#[test]
fn ssot_each_table_has_the_columns_its_insert_writes_and_a_name() -> Result<(), String> {
    let all = rows()?;
    fn counted<S: store::stored::Lends>(what: &str, row: &S) -> Result<(), String> {
        let table = S::table();
        let _insert = fine(what, row.insert().map_err(Refusal::from))?;
        let built = table.get_columns().len();
        if table.get_table_name().is_none() {
            return Err(format!("{what}: the table has no name"));
        }
        if built == S::columns().len() {
            Ok(())
        } else {
            Err(format!("{what}: the table builds {built} columns, the insert writes {}", S::columns().len()))
        }
    }
    counted("the unit", &all.start)?;
    counted("the fact", &all.fact)?;
    counted("the holding", &all.holding)?;
    counted("the version", &all.version)
}

#[test]
fn correct_a_stored_row_with_a_column_missing_null_or_of_another_kind_is_refused_by_name() -> Result<(), String> {
    let all = rows()?;
    let stored = Row::<LooseText>::of(&all.version)?;
    let columns = <VersionRow>::columns();
    let first = columns.first().ok_or("the version table has no columns")?;
    let time_column = columns.get(4).ok_or("the version table has no time column")?;
    let missing = stored.without(first);
    if VersionRow::<base::mark::Read>::read(&missing) != Err(Refusal::Unit(UnitRefusal::StoredColumnMissing)) {
        return Err(String::from("a missing column was not refused as StoredColumnMissing"));
    }
    let wrong_kind = Row::<LooseText>::of(&all.version)?.with(time_column, Cell::Text(String::from("not a time")));
    if VersionRow::<base::mark::Read>::read(&wrong_kind) != Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)) {
        return Err(String::from("a text where a time belongs was not refused as StoredKindMismatch"));
    }
    let null = Row::<LooseText>::of(&all.version)?.with(time_column, Cell::Absent(Kind::Time));
    if VersionRow::<base::mark::Read>::read(&null) != Err(Refusal::Unit(UnitRefusal::StoredNull)) {
        return Err(String::from("a null where a time belongs was not refused as StoredNull"));
    }
    Ok(())
}

#[test]
fn correct_a_stored_number_no_parser_accepts_is_refused_not_replaced() -> Result<(), String> {
    let all = rows()?;
    let columns = <VersionRow>::columns();
    let version_column = columns.get(2).ok_or("the version table has no version column")?;
    let zero = Row::<LooseText>::of(&all.version)?.with(version_column, Cell::Int(0));
    if VersionRow::<base::mark::Read>::read(&zero) != Err(Refusal::VersionBelowOne) {
        return Err(String::from("version 0 read back from the store was not refused"));
    }
    let line_columns = <HoldingRow>::columns();
    let amount_column = line_columns.get(3).ok_or("the holding table has no amount column")?;
    let lowest = Row::<LooseText>::of(&all.holding)?.with(amount_column, Cell::Int(i64::MIN));
    if HoldingRow::<base::mark::Read>::read(&lowest) != Err(Refusal::Unit(UnitRefusal::AmountOutOfRange)) {
        return Err(String::from("the lowest i64 as an amount read back from the store was not refused"));
    }
    Ok(())
}

#[test]
fn correct_a_fact_value_decodes_only_from_its_tag_and_exact_bytes() -> Result<(), String> {
    want("a tag no variant has", FactType::from_number(99).map_err(Refusal::from), Refusal::Unit(UnitRefusal::FactTypeUnknown))?;
    want("no type is numbered 0 (the relation tag is gone)", FactType::from_number(0).map_err(Refusal::from), Refusal::Unit(UnitRefusal::FactTypeUnknown))?;
    want("a time of 3 bytes", FactValue::decode(FactType::Time, &[1, 2, 3]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    want("an amount of 3 bytes", FactValue::decode(FactType::Amount, &[1, 2, 3]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    want("a flag of 2 bytes", FactValue::decode(FactType::YesNo, &[0, 1]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    want("a flag byte of 2", FactValue::decode(FactType::YesNo, &[2]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::ValueFlagInvalid))?;
    want("text that is not utf-8", FactValue::decode(FactType::Text, &[0xff, 0xfe]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::ValueNotUtf8))?;
    want(
        "a time before 1970",
        FactValue::decode(FactType::Time, &(-1_i64).to_be_bytes()).map_err(Refusal::from),
        Refusal::Unit(UnitRefusal::TimeBeforeEpoch),
    )?;
    want("an amount of the lowest i64", FactValue::decode(FactType::Amount, &i64::MIN.to_be_bytes()).map_err(Refusal::from), Refusal::Unit(UnitRefusal::AmountOutOfRange))?;
    fine("a flag byte of 1", FactValue::decode(FactType::YesNo, &[1])).map(|_flag| ())
}

#[test]
fn ssot_a_number_fact_is_stored_and_read_back_as_itself() -> Result<(), String> {
    // founder-rulings.md#atoms-and-units, 2026-11-12: "add number."
    let (wall, unit, tx) = (id::issue(), id::issue(), id::issue());
    let numbers = [i64::MIN, -7, 0, 1, i64::MAX];
    let mut stated: Vec<Statement> = Vec::new();
    for number in numbers {
        stated.push(Statement::assert(checked::checked(attribute::issue(), &FactValue::number(number))?));
    }
    let sides = Sides::declare(Permit::Refused, Permit::Refused);
    let by = transacted::by(wall, tx, 0)?;
    let started = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &stated, &no_holdings(by.header())?) })?;
    let (start, changes) = started.into_parts();
    let (facts, _lines) = changes.into_rows();
    if facts.len() != numbers.len() {
        return Err(format!("{} numbers stated, {} fact rows", numbers.len(), facts.len()));
    }
    for fact in &facts {
        if fact.value().fact_type() != FactType::Number {
            return Err(format!("a number stored under the tag {:?}", fact.value().fact_type()));
        }
        read_back::<_, FactRow<base::mark::Read>>("the number fact", fact)?;
    }
    let first = facts.first().ok_or("no number fact row to store")?;
    run(stored_in_postgres(&start, first, &facts))?;
    want("a number of 3 bytes", FactValue::decode(FactType::Number, &[1, 2, 3]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    let tag = fine("the number tag", FactType::from_number(FactType::Number.number()))?;
    if tag == FactType::Number { Ok(()) } else { Err(format!("tag {} reads as {tag:?}", FactType::Number.number())) }
}

/// Run a test's future on a runtime of its own.
fn run<T>(future: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(|failure| format!("{failure:?}"))?;
    runtime.block_on(future)
}

/// A row's own insert, built by the store, sent as it is (its tag's slot filled with a leaf of zeros, as an attack on the door
/// does, so only the table's own checks answer); `fact_type` replaces the value_tag cell when given. The database's answer is
/// read as the engine reads it.
async fn sent<S: Lends>(pool: &sqlx::PgPool, row: &S, fact_type: Option<i64>) -> Result<Result<(), engine::refusal::Refusal>, String> {
    let insert = row.insert().map_err(|failure| format!("{failure:?}"))?;
    let sql = insert.sql().to_owned();
    let mut values = insert.values().to_vec();
    let last = values.len().checked_sub(1).ok_or("the insert holds no value")?;
    if !matches!(insert.slots(), [(at, _leaf)] if *at == last) {
        return Err(String::from("the insert's last value is not the tag's slot"));
    }
    let slot = values.last_mut().ok_or("the insert holds no value")?;
    *slot = sea_query::Value::Bytes(Some(vec![0; 32]));
    if let Some(number) = fact_type {
        let at = S::columns().iter().position(|column| column.unquoted() == FactColumn::Tag.unquoted()).ok_or("the table has no value_tag column")?;
        *values.get_mut(at).ok_or("the insert has no value for value_tag")? = sea_query::Value::BigInt(Some(number));
    }
    let mut query = sqlx::query(&sql);
    for value in values {
        query = engine::bind::Param::of(value).map_err(|failure| format!("{failure:?}"))?.bind(query);
    }
    Ok(query.execute(pool).await.map(|_sent| ()).map_err(engine::refusal::Refusal::from))
}

/// The facts table as the engine's migrator makes it, in a database of its own on `DATABASE_URL`: the number fact rows are
/// admitted by the table's check on the tag, and a tag no `FactType` holds is refused by it with the check violation, 23514.
async fn stored_in_postgres(start: &Start, first: &FactRow, facts: &[FactRow]) -> Result<(), String> {
    use sqlx::migrate::MigrateDatabase;
    let shown = |failure: &dyn std::fmt::Debug| format!("{failure:?}");
    let base = std::env::var("DATABASE_URL").map_err(|failure| format!("DATABASE_URL is not set: {failure}"))?;
    let (server, _database) = base.rsplit_once('/').ok_or("DATABASE_URL has no database name")?;
    let url = format!("{server}/{}", format!("ssot_{}", id::issue()).replace('-', ""));
    sqlx::postgres::Postgres::create_database(&url).await.map_err(|failure| shown(&failure))?;
    let pool = sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&url).await.map_err(|failure| shown(&failure))?;
    let result = checked_by_postgres(&pool, start, first, facts).await;
    pool.close().await;
    sqlx::postgres::Postgres::drop_database(&url).await.map_err(|failure| shown(&failure))?;
    result
}

async fn checked_by_postgres(pool: &sqlx::PgPool, start: &Start, first: &FactRow, facts: &[FactRow]) -> Result<(), String> {
    sqlx::migrate::Migrator {
        migrations: std::borrow::Cow::Owned(engine::schema::Step::migrations()),
        ignore_missing: false,
        locking: true,
        no_tx: false,
    }
    .run(pool)
    .await
    .map_err(|failure| format!("{failure:?}"))?;
    sent(pool, start, None).await?.map_err(|refusal| format!("the unit's start was refused: {refusal:?}"))?;
    let want = engine::refusal::Refusal::state("23514").map_err(|failure| format!("{failure:?}"))?;
    for unheld in [0_i64, 99] {
        match sent(pool, first, Some(unheld)).await? {
            Err(engine::refusal::Refusal::CheckViolation(found)) if found == want => {}
            other => return Err(format!("a fact row under the tag {unheld}: want SQLSTATE 23514, got {other:?}")),
        }
    }
    for fact in facts {
        sent(pool, fact, None).await?.map_err(|refusal| format!("the number tag {} was not admitted: {refusal:?}", FactType::Number.number()))?;
    }
    Ok(())
}

/// The holdings of a transaction whose paths move nothing: none.
pub(crate) fn no_holdings(by: &Header<engine::cause::Cause, base::mark::Lent>) -> Result<Holdings, String> {
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    opened::holdings(by, id::issue(), sides, measure::issue(), &[], &BTreeMap::new())?.map_err(|r| format!("no holdings refused: {r:?}"))
}
