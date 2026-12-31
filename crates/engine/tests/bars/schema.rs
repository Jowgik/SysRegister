//! The schema and the store's reading and error mapping: every unit's table is a numbered step that keeps its number; a step
//! applied is recorded and one whose statement changed is refused; every kind a row may leave absent reads back absent or
//! present, and a value of another kind, a null where a value belongs or a missing column is refused by its own variant;
//! every error of the database is a typed refusal with its SQLSTATE.

use crate::common::{Failure, fresh, outside_count, run};
use engine::bind::Param;
use engine::migrate::migrator_of;
use engine::refusal::Refusal;
use engine::schema::Step;
use engine::store::Prepared;
use engine::read::Read;
use engine::walls::Walls;
use engine::writer::Clock;

use sea_query::{Alias, Expr, ExprTrait, Iden, Index, PostgresQueryBuilder, Query, Table, TableCreateStatement};
use sqlx::postgres::PgPoolOptions;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use std::borrow::Cow;
use std::sync::Arc;
use base::id::{self, Uuid};
use base::leaf;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Cells, Insert, Kind, Lends, Reads, RowColumn, Stored, tagged};
use base::time;

/// The columns of a table made only for these checks, one nullable column of every kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum ProbeColumn {
    Table,
    Wall,
    Key,
    Id,
    Time,
    Int,
    Flag,
    Text,
    Bytes,
    Leaf,
    PrimaryKey,
    KeyNotNegative,
}

impl Iden for ProbeColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => "probe",
            Self::Wall => "wall",
            Self::Key => "key",
            Self::Id => "id",
            Self::Time => "at",
            Self::Int => "int",
            Self::Flag => "flag",
            Self::Text => "text",
            Self::Bytes => "bytes",
            Self::Leaf => "leaf",
            Self::PrimaryKey => "probe_key",
            Self::KeyNotNegative => "probe_key_not_negative",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Probe<M = base::mark::Lent> {
    wall: Uuid,
    key: i64,
    id: Option<Uuid>,
    time: Option<i64>,
    int: Option<i64>,
    flag: Option<bool>,
    text: Option<String>,
    bytes: Option<Vec<u8>>,
    leaf: Option<[u8; 32]>,
    mark: std::marker::PhantomData<M>,
}

impl Probe {
    /// The probe as the store holds it once written: read back, never written again.
    fn kept(&self) -> Probe<base::mark::Read> {
        Probe {
            wall: self.wall,
            key: self.key,
            id: self.id,
            time: self.time,
            int: self.int,
            flag: self.flag,
            text: self.text.clone(),
            bytes: self.bytes.clone(),
            leaf: self.leaf,
            mark: std::marker::PhantomData,
        }
    }
}

fn cell<T>(held: Option<&T>, kind: Kind, present: impl Fn(&T) -> Cell) -> Cell {
    match held {
        Some(value) => present(value),
        None => Cell::Absent(kind),
    }
}

impl<M> Stored for Probe<M> {
    type Mark = M;
    type Column = ProbeColumn;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;
    type Refusal = UnitRefusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(ProbeColumn::Table)
            .col(Kind::Id.column(ProbeColumn::Wall))
            .col(Kind::Int.column(ProbeColumn::Key))
            .col(Kind::Id.absent_column(ProbeColumn::Id))
            .col(Kind::Time.absent_column(ProbeColumn::Time))
            .col(Kind::Int.absent_column(ProbeColumn::Int))
            .col(Kind::Flag.absent_column(ProbeColumn::Flag))
            .col(Kind::Text.absent_column(ProbeColumn::Text))
            .col(Kind::Bytes.absent_column(ProbeColumn::Bytes))
            .col(Kind::Leaf.absent_column(ProbeColumn::Leaf))
            .primary_key(Index::create().name(ProbeColumn::PrimaryKey.unquoted()).col(ProbeColumn::Key))
            .check((ProbeColumn::KeyNotNegative, Expr::col(ProbeColumn::Key).gte(0)))
            .to_owned()
    }

    fn columns() -> Vec<ProbeColumn> {
        vec![
            ProbeColumn::Wall,
            ProbeColumn::Key,
            ProbeColumn::Id,
            ProbeColumn::Time,
            ProbeColumn::Int,
            ProbeColumn::Flag,
            ProbeColumn::Text,
            ProbeColumn::Bytes,
            ProbeColumn::Leaf,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Int(self.key),
            cell(self.id.as_ref(), Kind::Id, |id| Cell::Id(*id)),
            cell(self.time.as_ref(), Kind::Time, |time| Cell::Time(*time)),
            cell(self.int.as_ref(), Kind::Int, |int| Cell::Int(*int)),
            cell(self.flag.as_ref(), Kind::Flag, |flag| Cell::Flag(*flag)),
            cell(self.text.as_ref(), Kind::Text, |text| Cell::Text(text.clone())),
            cell(self.bytes.as_ref(), Kind::Bytes, |bytes| Cell::Bytes(bytes.clone())),
            cell(self.leaf.as_ref(), Kind::Leaf, |leaf| Cell::Leaf(*leaf)),
        ])
    }
}

impl Lends for Probe {}

impl Reads for Probe<base::mark::Read> {
    fn read(cells: &dyn Cells<ProbeColumn>) -> Result<Self, UnitRefusal> {
        Ok(Self {
            wall: cells.id(&ProbeColumn::Wall)?,
            key: cells.int(&ProbeColumn::Key)?,
            id: cells.id_or_absent(&ProbeColumn::Id)?,
            time: cells.time_or_absent(&ProbeColumn::Time)?,
            int: cells.int_or_absent(&ProbeColumn::Int)?,
            flag: cells.flag_or_absent(&ProbeColumn::Flag)?,
            text: cells.text_or_absent(&ProbeColumn::Text)?.map(str::to_owned),
            bytes: cells.bytes_or_absent(&ProbeColumn::Bytes)?.map(<[u8]>::to_vec),
            leaf: cells.leaf_or_absent(&ProbeColumn::Leaf)?,
            mark: std::marker::PhantomData,
        })
    }
}

/// Reads the text column as an id: a value of another kind than its column's.
#[derive(Debug)]
struct Crossed;

impl Stored for Crossed {
    type Mark = base::mark::Read;
    type Column = ProbeColumn;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;
    type Refusal = UnitRefusal;

    fn table() -> TableCreateStatement {
        <Probe>::table()
    }

    fn columns() -> Vec<ProbeColumn> {
        vec![ProbeColumn::Text]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Absent(Kind::Text)])
    }
}

impl Reads for Crossed {
    fn read(cells: &dyn Cells<ProbeColumn>) -> Result<Self, UnitRefusal> {
        let _crossed = cells.id_or_absent(&ProbeColumn::Text)?;
        Ok(Self)
    }
}

/// Selects the key column only and reads a column it left out: a column the select did not carry.
#[derive(Debug)]
struct Narrow;

impl Stored for Narrow {
    type Mark = base::mark::Read;
    type Column = ProbeColumn;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;
    type Refusal = UnitRefusal;

    fn table() -> TableCreateStatement {
        <Probe>::table()
    }

    fn columns() -> Vec<ProbeColumn> {
        vec![ProbeColumn::Key]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Int(0)])
    }
}

impl Reads for Narrow {
    fn read(cells: &dyn Cells<ProbeColumn>) -> Result<Self, UnitRefusal> {
        let _left_out = cells.text_or_absent(&ProbeColumn::Text)?;
        Ok(Self)
    }
}

/// Reads a nullable column as one that always holds a value: a null where a value belongs.
#[derive(Debug)]
struct Demanding;

impl Stored for Demanding {
    type Mark = base::mark::Read;
    type Column = ProbeColumn;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;
    type Refusal = UnitRefusal;

    fn table() -> TableCreateStatement {
        <Probe>::table()
    }

    fn columns() -> Vec<ProbeColumn> {
        vec![ProbeColumn::Id]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Absent(Kind::Id)])
    }
}

impl Reads for Demanding {
    fn read(cells: &dyn Cells<ProbeColumn>) -> Result<Self, UnitRefusal> {
        let _demanded = cells.id(&ProbeColumn::Id)?;
        Ok(Self)
    }
}

fn with_probe(steps: &[Migration]) -> Result<Migrator, Failure> {
    let mut migrations: Vec<Migration> = steps.to_vec();
    let next = match migrations.iter().map(|migration| migration.version).max() {
        Some(last) => last.checked_add(1).ok_or(Failure::overflow("a step number"))?,
        None => 1,
    };
    migrations.push(Migration::new(
        next,
        Cow::Borrowed("probe"),
        MigrationType::Simple,
        Prepared::checked(tagged(<Probe>::table()).build(PostgresQueryBuilder)),
        false,
    ));
    let mut migrator = migrator_of(migrations);
    let _strict = migrator.set_ignore_missing(false);
    Ok(migrator)
}

/// A statement the test sends: its text, its values with each tag's slot an absent leaf, and each slot's place and the leaf its tag
/// is made over, as `store::stored::Insert` holds them.
struct Sent {
    sql: String,
    values: Vec<sea_query::Value>,
    slots: Vec<(usize, [u8; 32])>,
}

/// The insert a row lends, as the test sends it.
fn sent(insert: &Insert) -> Sent {
    Sent { sql: insert.sql().to_owned(), values: insert.values().to_vec(), slots: insert.slots().to_vec() }
}

/// The insert of `cells` as one row of the probe's table, built by sea-query outside the row's own door, its tag's slot last.
fn raw(cells: Vec<Cell>) -> Result<Sent, Failure> {
    let row: Vec<sea_query::Value> = cells.into_iter().map(Cell::value).collect();
    let mut insert = Query::insert();
    let _table = insert.into_table(ProbeColumn::Table).columns(<Probe>::columns().into_iter().map(sea_query::IntoIden::into_iden).chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]));
    let _row = insert.values(row.iter().cloned().map(Expr::val).chain([Expr::val(Cell::Absent(Kind::Leaf).value())])).map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
    let (sql, values) = insert.build(PostgresQueryBuilder);
    let leaf = ::store::tag::row_leaf(&sql, &row)?;
    Ok(Sent { sql, values: values.0, slots: vec![(row.len(), leaf)] })
}

/// The seven nullable cells of a probe row, each stated absent.
fn absent_cells() -> Vec<Cell> {
    [Kind::Id, Kind::Time, Kind::Int, Kind::Flag, Kind::Text, Kind::Bytes, Kind::Leaf].into_iter().map(Cell::Absent).collect()
}

/// A probe row of `key` in `wall` whose nullable cell number `place` is `offending` and the others absent.
fn row_with(wall: Uuid, key: i64, place: usize, offending: &Cell) -> Vec<Cell> {
    let mut cells = vec![Cell::Id(wall), Cell::Int(key)];
    cells.extend(absent_cells().into_iter().enumerate().map(|(at, absent)| if at == place { offending.clone() } else { absent }));
    cells
}

fn at(wall: Uuid, key: i64) -> Probe {
    Probe { wall, key, id: None, time: None, int: None, flag: None, text: None, bytes: None, leaf: None, mark: std::marker::PhantomData }
}

/// A wall of the probe's rows: founded for an origin of its own, its key held by the engine's key service.
async fn probe_wall(walls: &Arc<Walls>) -> Result<engine::writer::Writer, Failure> {
    <crate::common::World as crate::common::Walled>::found_on(walls, &mut crate::common::World::mounting(), Clock::System).await
}

/// The row sent by the test's own connection, outside the engine, as one who holds the wall's key would send it: the statement
/// sea-query built, its tag made under the wall's key over the row's leaf (design.md E4), and the database's answer read as the
/// engine reads it. The engine's own transaction is not the test's to begin.
async fn inserted(url: &str, keys: &Arc<dyn engine::keys::KeyService>, wall: Uuid, insert: &Sent) -> Result<Result<(), Refusal>, Failure> {
    let mut values = insert.values.clone();
    for &(at, row) in &insert.slots {
        let tag = keys.wall_key(wall).await?.tag(&row).map_err(Refusal::from)?;
        let slot = values.get_mut(at).ok_or_else(|| Failure::missing("value of the statement at the tag's slot", &at))?;
        *slot = sea_query::Value::Bytes(Some(tag.to_vec()));
    }
    let mut query = sqlx::query(Prepared::checked(insert.sql.clone()));
    for value in values {
        query = Param::of(value)?.bind(query);
    }
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await?;
    let done = query.execute(&pool).await.map(|_sent| ()).map_err(Refusal::from);
    pool.close().await;
    Ok(done)
}

#[test]
fn schema_every_unit_table_is_a_numbered_step_that_keeps_its_number() -> Result<(), Failure> {
    let numbers: Vec<i64> = Step::each().map(|step| step.number()).collect();
    // Step 10 (the seal entries) left with the entries held as columns of the seal blocks (founder-rulings.md#the-test, "4. ok");
    // steps 11 (the kinds) and 15 (the kind each unit started as) left with the kind (founder-rulings.md#fact-and-unit), and
    // step 18 (a node's facts with no versions) left with the node's state held as the record holds it
    // (founder-rulings.md#state, "T is ok."); a step keeps its number, so those numbers are not used again and the others
    // stay where they were. Step 27 (the membership reference columns) left with the membership row holding its reference columns
    // itself (design.md section 3); steps 35 (the grant nodes), 36 (the act nodes), 37 (the wall root nodes), 38 and 39 (the lookups of the current fact and holding of a unit) are new; 41 (the repeats) and 42 (a repeat's block's reference) are new (Decided 2026-11-14b, A and B); 43 to 49 (the lookups the seal reads a commit's rows by, bar 14) are new; 50 (the attempts) is new (Decided 2026-11-15c); 51 (the kind declarations) left with 0bec6035, a kind living only as the sealed act that carries it, and its number is not used again.
    if numbers != [1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 13, 14, 16, 17, 19, 20, 21, 22, 23, 24, 25, 26, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 54, 55, 56, 57, 58, 59, 60] {
        return Err(Failure::unequal("the numbers of the steps", "1 to 9, 12 to 14, 16, 17, 19 to 26, 28 to 50 and 54 to 60 in order", &numbers));
    }
    let named: Vec<(&str, i64)> = Step::each().map(|step| (step.description(), step.number())).collect();
    let pinned = [
        ("units", 1),
        ("unit versions", 2),
        ("facts", 3),
        ("holdings", 4),
        ("triggers", 5),
        ("transactions", 6),
        ("paths", 7),
        ("trigger times", 8),
        ("seal blocks", 9),
        ("fact declarations", 12),
        ("fact declaration ends", 13),
        ("measures", 14),
        ("measure ends", 16),
        ("nodes", 17),
        ("actions", 19),
        ("memberships", 20),
        ("trigger keys shared", 21),
        ("trigger asks", 22),
        ("transaction facts", 23),
        ("node versions", 24),
        ("node facts", 25),
        ("node current", 26),
        ("membership references", 28),
        ("trigger facts", 29),
        ("action facts", 30),
        ("action transactions", 31),
        ("trigger transactions", 32),
        ("origin keys", 33),
        ("origin key ends", 34),
        ("grant nodes", 35),
        ("act nodes", 36),
        ("wall root nodes", 37),
        ("fact lookup", 38),
        ("holding lookup", 39),
        ("commands", 40),
        ("repeats", 41),
        ("repeat blocks", 42),
        ("unit lookup", 43),
        ("action lookup", 44),
        ("node version lookup", 45),
        ("node fact lookup", 46),
        ("node current lookup", 47),
        ("origin key lookup", 48),
        ("origin key end lookup", 49),
        ("attempts", 50),
        ("migration verdict", 54),
        ("row security", 55),
        ("founded walls", 56),
        ("request log", 57),
        ("refusal units", 58),
        ("refusal seals", 59),
    ];
    if named != pinned {
        return Err(Failure::unequal("the name and the number of each committed step", &pinned, &named));
    }
    for step in Step::each() {
        let migration = step.migration();
        let statement = step.statement().sql();
        if migration.version != step.number() {
            return Err(Failure::unequal("the number of a step's migration", &step.number(), &migration.version));
        }
        if migration.sql.as_str() != statement && !migration.sql.as_str().starts_with(&format!("{statement}; ")) {
            return Err(Failure::unequal("what a step records, its statement and its verdict", &statement, &migration.sql.as_str()).within(&step.number()));
        }
    }
    let all = Step::migrations();
    if all.len() == Step::each().count() { Ok(()) } else { Err(Failure::unequal("the count of steps the migrator holds", &Step::each().count(), &all.len())) }
}

#[test]
fn schema_the_migrator_applies_each_step_once_and_a_changed_step_is_refused() -> Result<(), Failure> {
    run(async {
        let (store, url, _keys) = fresh(4).await?;
        store.migrate().await?;
        let applied = outside_count(&url, Alias::new("_sqlx_migrations")).await?;
        let held = i64::try_from(Step::each().count())?;
        if applied != held {
            return Err(Failure::unequal("the steps recorded after a second run, each once", &held, &applied));
        }
        let mut changed: Vec<Migration> = Step::migrations();
        let first = changed.first_mut().ok_or_else(|| Failure::missing("first step", "the migrations"))?;
        *first = Migration::new(
            1,
            Cow::Borrowed("units"),
            MigrationType::Simple,
            Prepared::checked(Step::Versions.statement().sql()),
            false,
        );
        let mut altered = migrator_of(changed);
        let _strict = altered.set_ignore_missing(false);
        match store.apply(&altered).await {
            Err(Refusal::MigrationMismatch(_)) => {}
            other => return Err(Failure::unequal("a step whose statement changed after it was applied", "MigrationMismatch", &other)),
        }
        store.apply(&with_probe(&Step::migrations())?).await?;
        let total = outside_count(&url, Alias::new("_sqlx_migrations")).await?;
        let want = held.checked_add(1).ok_or(Failure::overflow("a count of steps"))?;
        if total == want { Ok(()) } else { Err(Failure::unequal("the steps recorded after a new step at the end", &want, &total)) }
    })
}

#[test]
fn correct_every_kind_reads_present_and_absent_and_refuses_a_value_that_is_not_its_kind() -> Result<(), Failure> {
    run(async {
        let (store, url, keys) = fresh(4).await?;
        let store = Arc::new(store);
        store.apply(&with_probe(&Step::migrations())?).await?;
        let leaf = leaf::parse(&[7_u8; 32])?;
        let writer = probe_wall(&store).await?;
        let wall = writer.wall();
        let full = Probe {
            wall,
            key: 1,
            id: Some(id::issue()),
            time: Some(time::parse(5)?),
            int: Some(-9),
            flag: Some(true),
            text: Some(String::from("a text")),
            bytes: Some(vec![0, 255]),
            leaf: Some(leaf),
            mark: std::marker::PhantomData,
        };
        let empty = at(wall, 2);
        for row in [&full, &empty] {
            inserted(&url, &keys, wall, &sent(&row.insert()?)).await??;
        }
        let select = |key: i64| Read::<Probe<base::mark::Read>>::of().map(|read| read.equals(ProbeColumn::Key, Cell::Int(key)));
        for held in [&full, &empty] {
            let read: Vec<Probe<base::mark::Read>> = store.select(&writer, &select(held.key)?).await?;
            if read.as_slice() != std::slice::from_ref(&held.kept()) {
                return Err(Failure::unequal("a row read back", held, &read));
            }
        }
        let bad = [
            (3, 0, Cell::Bytes(vec![0; 16]), UnitRefusal::IdNotVersion7),
            (4, 1, Cell::Int(-1), UnitRefusal::TimeBeforeEpoch),
            (5, 6, Cell::Bytes(vec![1; 31]), UnitRefusal::LeafNotThirtyTwoBytes),
            (6, 0, Cell::Bytes(vec![1; 15]), UnitRefusal::StoredIdNotSixteenBytes),
        ];
        for (key, place, offending, expected) in bad {
            inserted(&url, &keys, wall, &raw(row_with(wall, key, place, &offending))?).await??;
            match store.select::<Probe<base::mark::Read>>(&writer, &select(key)?).await {
                Err(Refusal::Unit(found)) if found == expected => {}
                other => return Err(Failure::unrefused(&expected, &other).within(&("key", key))),
            }
        }
        match store.select::<Narrow>(&writer, &Read::<Narrow>::of()?).await {
            Err(Refusal::Unit(UnitRefusal::StoredColumnMissing)) => {}
            other => return Err(Failure::unrefused(&UnitRefusal::StoredColumnMissing, &other).within("a column the select left out")),
        }
        let text_as_id = Read::<Crossed>::of()?.equals(ProbeColumn::Key, Cell::Int(1));
        match store.select::<Crossed>(&writer, &text_as_id).await {
            Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)) => {}
            other => return Err(Failure::unrefused(&UnitRefusal::StoredKindMismatch, &other).within("a text read as an id")),
        }
        let null_as_value = Read::<Demanding>::of()?.equals(ProbeColumn::Key, Cell::Int(2));
        match store.select::<Demanding>(&writer, &null_as_value).await {
            Err(Refusal::Unit(UnitRefusal::StoredNull)) => Ok(()),
            other => Err(Failure::unrefused(&UnitRefusal::StoredNull, &other).within("a null where a value belongs")),
        }
    })
}

#[test]
fn correct_a_read_condition_on_a_column_its_units_table_does_not_have_is_refused_and_one_it_does_not_select_is_taken() -> Result<(), Failure> {
    // A column of another table is no `S::Column` of the unit's read (`Rows::equals` takes the unit's own column type), so that
    // read does not compile: the refusal StatementMismatch this check met at run time is now the type's.
    // A column of the table the unit does not select is taken: the condition is made, with no refusal to give.
    let _taken = Read::<Crossed>::of()?.equals(ProbeColumn::Key, Cell::Int(1));
    Ok(())
}

#[test]
fn correct_every_error_of_the_database_is_a_typed_refusal_with_its_sql_state() -> Result<(), Failure> {
    run(async {
        let (store, url, keys) = fresh(4).await?;
        let store = Arc::new(store);
        store.apply(&with_probe(&Step::migrations())?).await?;
        let writer = probe_wall(&store).await?;
        let wall = writer.wall();
        inserted(&url, &keys, wall, &sent(&at(wall, 1).insert()?)).await??;
        let state = |code: &str| Refusal::state(code);
        match inserted(&url, &keys, wall, &sent(&at(wall, 1).insert()?)).await? {
            Err(Refusal::UniqueViolation(found)) if found == state("23505")? => {}
            other => return Err(Failure::unrefused(&Refusal::UniqueViolation(state("23505")?), &other).within("a key twice")),
        }
        match inserted(&url, &keys, wall, &sent(&at(wall, -1).insert()?)).await? {
            Err(Refusal::CheckViolation(found)) if found == state("23514")? => {}
            other => return Err(Failure::unrefused(&Refusal::CheckViolation(state("23514")?), &other).within("a check broken")),
        }
        let mut null_key = vec![Cell::Id(wall), Cell::Absent(Kind::Int)];
        null_key.extend(absent_cells());
        match inserted(&url, &keys, wall, &raw(null_key)?).await? {
            Err(Refusal::NotNullViolation(found)) if found == state("23502")? => {}
            other => return Err(Failure::unrefused(&Refusal::NotNullViolation(state("23502")?), &other).within("a null in a column that holds a value")),
        }
        let mut nowhere = Query::insert();
        let _table = nowhere.into_table(Alias::new("nowhere")).columns([Alias::new("key")]);
        let _row = nowhere.values([Expr::val(1_i64)])?;
        let (sql, values) = nowhere.build(PostgresQueryBuilder);
        match inserted(&url, &keys, wall, &Sent { sql, values: values.0, slots: Vec::new() }).await? {
            Err(Refusal::DatabaseOther(found)) if found == state("42P01")? => {}
            other => return Err(Failure::unrefused(&Refusal::DatabaseOther(state("42P01")?), &other).within("a table that does not exist")),
        }
        for (text, why) in [("2350", "four characters"), ("23a05", "a lower case letter"), ("23-05", "a dash"), ("", "no characters")] {
            match Refusal::state(text) {
                Err(Refusal::SqlStateMalformed) => {}
                other => return Err(Failure::unrefused(&Refusal::SqlStateMalformed, &other).within(why)),
            }
        }
        if &state("23505")? == b"23505" { Ok(()) } else { Err(Failure::unequal("the five characters a SQLSTATE shows", b"23505", &state("23505")?)) }
    })
}
