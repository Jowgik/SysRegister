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
use support::failure::Failure;
use transaction::Header;

// A row as the store would hand it back: each column with its cell; a text read takes a cell stated absent of any kind as absent.
use support::row::{LooseText, Row};

struct Rows {
    start: Start,
    fact: FactRow,
    holding: HoldingRow,
    version: VersionRow,
}

fn rows() -> Result<Rows, Failure> {
    let wall = id::issue();
    let (unit, tx) = (id::issue(), id::issue());
    let sides = Sides::declare(Permit::Allowed, Permit::Refused);
    let value = FactValue::text(fine("a text", text::parse("a name"))?)?;
    let statement = Statement::assert(checked::checked(attribute::issue(), &value)?);
    let by = transacted::by(wall, tx, 0)?;
    let held = fine("holdings", opened::holdings(by.header(), unit, sides.clone(), measure::issue(), &[-4], &BTreeMap::new())?)?;
    let begun = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1)?), &mut Lines::begin(), &[statement], &held) })?;
    let at = time::parse(7)?;
    let version = fine("version 1", { let hd = (transacted::by(wall, tx, at)?.header()).clone(); VersionRow::following(&Last::Never, begun.changes(), hd.wall(), hd.id(), hd.time()).map(|made| made.row()) })?;
    let (start, changes) = begun.into_parts();
    let (facts, holdings) = changes.into_rows();
    let fact = facts.into_iter().next().ok_or_else(|| Failure::missing("fact the start made", &start))?;
    let holding = holdings.into_iter().next().ok_or_else(|| Failure::missing("line the start made", &start))?;
    Ok(Rows { start, fact, holding, version })
}

fn read_back<L: Stored, R: Reads>(what: &str, row: &L) -> Result<(), Failure> {
    let stored = Row::<LooseText>::of(row)?;
    let read = R::read(&stored).map_err(|refusal| Failure::unequal("the row read from its own cells", &"a row", &refusal).within(what))?;
    let (read, row) = (read.cells()?, row.cells()?);
    if read == row { Ok(()) } else { Err(Failure::unequal("the row read back", &row, &read).within(what)) }
}

#[test]
fn ssot_every_row_reads_back_as_the_row_its_cells_were_made_from() -> Result<(), Failure> {
    let all = rows()?;
    read_back::<_, Start<base::mark::Read>>("the unit", &all.start)?;
    read_back::<_, FactRow<base::mark::Read>>("the fact", &all.fact)?;
    read_back::<_, HoldingRow<base::mark::Read>>("the holding", &all.holding)?;
    read_back::<_, VersionRow<base::mark::Read>>("the version", &all.version)
}

#[test]
fn ssot_every_fact_value_variant_reads_back_as_itself() -> Result<(), Failure> {
    let (wall, unit, tx) = (id::issue(), id::issue(), id::issue());
    let values = [
        FactValue::time(time::parse(42)?)?,
        FactValue::amount(fine("an amount", base::amount::parse_minor(-9))?)?,
        FactValue::yes_no(true),
        FactValue::yes_no(false),
        FactValue::text(fine("a text", text::parse("zero is stated"))?)?,
        FactValue::bytes(fine("bytes", blob::parse(&[0, 1, 255]))?)?,
    ];
    let mut stated = vec![Statement::assert(checked::checked(attribute::issue(), &FactValue::yes_no(true))?)];
    for value in values {
        stated.push(Statement::retract(checked::checked(attribute::issue(), &value)?));
    }
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    let by = transacted::by(wall, tx, 0)?;
    let held = fine("holdings", opened::holdings(by.header(), unit, sides.clone(), measure::issue(), &[0], &BTreeMap::new())?)?;
    let begun = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1)?), &mut Lines::begin(), &stated, &held) })?;
    let (_start, changes) = begun.into_parts();
    let (facts, _lines) = changes.into_rows();
    for fact in facts {
        read_back::<_, FactRow<base::mark::Read>>(&format!("the fact {:?}", fact.value().fact_type()), &fact)?;
    }
    Ok(())
}

#[test]
fn ssot_each_table_has_the_columns_its_insert_writes_and_a_name() -> Result<(), Failure> {
    fn counted<S: Lends>(what: &str, row: &S) -> Result<(), Failure> {
        let table = S::table();
        let _insert = fine(what, row.insert().map_err(Refusal::from))?;
        let built = table.get_columns().len();
        if table.get_table_name().is_none() {
            return Err(Failure::missing("name of the table", what));
        }
        if built == S::columns().len() {
            Ok(())
        } else {
            Err(Failure::unequal("the columns the table builds, those the insert writes", &S::columns().len(), &built).within(what))
        }
    }
    let all = rows()?;
    counted("the unit", &all.start)?;
    counted("the fact", &all.fact)?;
    counted("the holding", &all.holding)?;
    counted("the version", &all.version)
}

#[test]
fn correct_a_stored_row_with_a_column_missing_null_or_of_another_kind_is_refused_by_name() -> Result<(), Failure> {
    let all = rows()?;
    let stored = Row::<LooseText>::of(&all.version)?;
    let columns = <VersionRow>::columns();
    let first = columns.first().ok_or_else(|| Failure::missing("column of the version table", &columns))?;
    let time_column = columns.get(4).ok_or_else(|| Failure::missing("time column of the version table", &columns))?;
    let missing = stored.without(first);
    if VersionRow::<base::mark::Read>::read(&missing) != Err(Refusal::Unit(UnitRefusal::StoredColumnMissing)) {
        return Err(Failure::unrefused(&UnitRefusal::StoredColumnMissing, &VersionRow::<base::mark::Read>::read(&missing)));
    }
    let wrong_kind = Row::<LooseText>::of(&all.version)?.with(time_column, &Cell::Text(String::from("not a time")));
    if VersionRow::<base::mark::Read>::read(&wrong_kind) != Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)) {
        return Err(Failure::unrefused(&UnitRefusal::StoredKindMismatch, &VersionRow::<base::mark::Read>::read(&wrong_kind)));
    }
    let null = Row::<LooseText>::of(&all.version)?.with(time_column, &Cell::Absent(Kind::Time));
    if VersionRow::<base::mark::Read>::read(&null) != Err(Refusal::Unit(UnitRefusal::StoredNull)) {
        return Err(Failure::unrefused(&UnitRefusal::StoredNull, &VersionRow::<base::mark::Read>::read(&null)));
    }
    Ok(())
}

#[test]
fn correct_a_stored_number_no_parser_accepts_is_refused_not_replaced() -> Result<(), Failure> {
    let all = rows()?;
    let columns = <VersionRow>::columns();
    let version_column = columns.get(2).ok_or_else(|| Failure::missing("version column of the version table", &columns))?;
    let zero = Row::<LooseText>::of(&all.version)?.with(version_column, &Cell::Int(0));
    if VersionRow::<base::mark::Read>::read(&zero) != Err(Refusal::VersionBelowOne) {
        return Err(Failure::unrefused(&Refusal::VersionBelowOne, &VersionRow::<base::mark::Read>::read(&zero)));
    }
    let line_columns = <HoldingRow>::columns();
    let amount_column = line_columns.get(3).ok_or_else(|| Failure::missing("amount column of the holding table", &line_columns))?;
    let lowest = Row::<LooseText>::of(&all.holding)?.with(amount_column, &Cell::Int(i64::MIN));
    if HoldingRow::<base::mark::Read>::read(&lowest) != Err(Refusal::Unit(UnitRefusal::AmountOutOfRange)) {
        return Err(Failure::unrefused(&UnitRefusal::AmountOutOfRange, &HoldingRow::<base::mark::Read>::read(&lowest)));
    }
    Ok(())
}

#[test]
fn correct_a_fact_value_decodes_only_from_its_tag_and_exact_bytes() -> Result<(), Failure> {
    want("a tag no variant has", FactType::from_number(99).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::FactTypeUnknown))?;
    want("no type is numbered 0 (the relation tag is gone)", FactType::from_number(0).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::FactTypeUnknown))?;
    want("a time of 3 bytes", FactValue::decode(&FactType::Time, &[1, 2, 3]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    want("an amount of 3 bytes", FactValue::decode(&FactType::Amount, &[1, 2, 3]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    want("a flag of 2 bytes", FactValue::decode(&FactType::YesNo, &[0, 1]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    want("a flag byte of 2", FactValue::decode(&FactType::YesNo, &[2]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::ValueFlagInvalid))?;
    want("text that is not utf-8", FactValue::decode(&FactType::Text, &[0xff, 0xfe]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::ValueNotUtf8))?;
    want(
        "a time before 1970",
        FactValue::decode(&FactType::Time, &(-1_i64).to_be_bytes()).map_err(Refusal::from),
        &Refusal::Unit(UnitRefusal::TimeBeforeEpoch),
    )?;
    want("an amount of the lowest i64", FactValue::decode(&FactType::Amount, &i64::MIN.to_be_bytes()).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::AmountOutOfRange))?;
    fine("a flag byte of 1", FactValue::decode(&FactType::YesNo, &[1])).map(|_flag| ())
}

#[test]
fn ssot_a_number_fact_is_stored_and_read_back_as_itself() -> Result<(), Failure> {
    // founder-rulings.md#atoms-and-units, 2026-11-12: "add number."
    let (wall, unit, tx) = (id::issue(), id::issue(), id::issue());
    let numbers = [i64::MIN, -7, 0, 1, i64::MAX];
    let mut stated: Vec<Statement> = Vec::new();
    for number in numbers {
        stated.push(Statement::assert(checked::checked(attribute::issue(), &FactValue::number(number))?));
    }
    let sides = Sides::declare(Permit::Refused, Permit::Refused);
    let by = transacted::by(wall, tx, 0)?;
    let begun = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1)?), &mut Lines::begin(), &stated, &no_holdings(by.header())?) })?;
    let (start, changes) = begun.into_parts();
    let (facts, _lines) = changes.into_rows();
    if facts.len() != numbers.len() {
        return Err(Failure::unequal("the fact rows, one a number stated", &numbers.len(), &facts.len()));
    }
    for fact in &facts {
        if fact.value().fact_type() != FactType::Number {
            return Err(Failure::unequal("the tag a number is stored under", &FactType::Number, &fact.value().fact_type()));
        }
        read_back::<_, FactRow<base::mark::Read>>("the number fact", fact)?;
    }
    let first = facts.first().ok_or_else(|| Failure::missing("number fact row to store", &facts))?;
    run(stored_in_postgres(&start, first, &facts))?;
    want("a number of 3 bytes", FactValue::decode(&FactType::Number, &[1, 2, 3]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::ValueBytesWrongLength))?;
    let tag = fine("the number tag", FactType::from_number(FactType::Number.number()))?;
    if tag == FactType::Number { Ok(()) } else { Err(Failure::unequal("the type the number tag reads as", &FactType::Number, &tag)) }
}

/// Run a test's future on a runtime of its own.
fn run<T>(future: impl Future<Output = Result<T, Failure>>) -> Result<T, Failure> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    runtime.block_on(future)
}

/// A row's own insert, built by the store, sent as it is (its tag's slot filled with a leaf of zeros, as an attack on the door
/// does, so only the table's own checks answer); `fact_type` replaces the `value_tag` cell when given. The database's answer is
/// read as the engine reads it.
async fn sent<S: Lends>(pool: &sqlx::PgPool, row: &S, fact_type: Option<i64>) -> Result<Result<(), engine::refusal::Refusal>, Failure> {
    let insert = row.insert()?;
    let sql = insert.sql().to_owned();
    let mut values = insert.values().to_vec();
    let last = values.len().checked_sub(1).ok_or_else(|| Failure::missing("value of the insert", &sql))?;
    if !matches!(insert.slots(), [(at, _leaf)] if *at == last) {
        return Err(Failure::unequal("the insert's last value, the tag's slot", &last, &insert.slots()));
    }
    let slot = values.last_mut().ok_or_else(|| Failure::missing("value of the insert", &sql))?;
    *slot = sea_query::Value::Bytes(Some(vec![0; 32]));
    if let Some(number) = fact_type {
        let at = S::columns().iter().position(|column| column.unquoted() == FactColumn::Tag.unquoted()).ok_or_else(|| Failure::missing("value_tag column of the insert", &sql))?;
        *values.get_mut(at).ok_or_else(|| Failure::missing("value of the insert for value_tag", &sql))? = sea_query::Value::BigInt(Some(number));
    }
    let mut query = sqlx::query(engine::store::Prepared::checked(sql));
    for value in values {
        query = engine::bind::Param::of(value)?.bind(query);
    }
    Ok(query.execute(pool).await.map(|_sent| ()).map_err(engine::refusal::Refusal::from))
}

/// The facts table as the engine's migrator makes it, in a database of its own on `DATABASE_URL`: the number fact rows are
/// admitted by the table's check on the tag, and a tag no `FactType` holds is refused by it with the check violation, 23514.
async fn stored_in_postgres(start: &Start, first: &FactRow, facts: &[FactRow]) -> Result<(), Failure> {
    use sqlx::migrate::MigrateDatabase;
    let base = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
    let url = format!("{server}/{}", format!("ssot_{}", id::issue()).replace('-', ""));
    sqlx::postgres::Postgres::create_database(&url).await?;
    let pool = sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let result = checked_by_postgres(&pool, start, first, facts).await;
    pool.close().await;
    sqlx::postgres::Postgres::drop_database(&url).await?;
    result
}

async fn checked_by_postgres(pool: &sqlx::PgPool, start: &Start, first: &FactRow, facts: &[FactRow]) -> Result<(), Failure> {
    engine::migrate::migrator_of(engine::schema::Step::migrations())
    .set_ignore_missing(false)
    .run(pool)
    .await
    ?;
    sent(pool, start, None).await??;
    let want = engine::refusal::Refusal::state("23514")?;
    for unheld in [0_i64, 99] {
        match sent(pool, first, Some(unheld)).await? {
            Err(engine::refusal::Refusal::CheckViolation(found)) if found == want => {}
            other => return Err(Failure::unequal("the database's refusal of a fact row under a tag no type holds", &want, &other).within(&unheld)),
        }
    }
    for fact in facts {
        sent(pool, fact, None).await??;
    }
    Ok(())
}

/// The holdings of a transaction whose paths move nothing: none.
pub(crate) fn no_holdings(by: &Header<engine::cause::Cause, base::mark::Lent>) -> Result<Holdings, Failure> {
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    Ok(opened::holdings(by, id::issue(), sides, measure::issue(), &[], &BTreeMap::new())??)
}
