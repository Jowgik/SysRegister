//! The attacker: a superuser connection of the test, outside the engine, that inserts, changes and removes rows of any table
//! with statements sea-query builds. A row is named by every cell it holds, so the attacker needs no column list of its own: the
//! unit's own `Stored` gives the table, the columns and the cells.

use support::failure::Failure;
use base::id;
use store::stored::{Cell, Kind, RowColumn, Stored};
use engine::bind::Param;
use sea_query::{Condition, Expr, ExprTrait, PostgresQueryBuilder, Query, Value};
use sqlx::postgres::{PgPool, PgPoolOptions};

/// What the database did with the attacker's statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Landed {
    /// One row was inserted, changed or removed.
    Accepted,
    /// The database's own key, reference or check refused it: its SQLSTATE and message.
    Refused(String),
}

pub(crate) struct Attacker {
    pool: PgPool,
}

/// The place of `column` among the cells of a row of `S`: its place in `S::columns()`, the one order of the row's cells, found
/// by the column's case and never by its name.
pub(crate) fn place<S: Stored>(column: &S::Column) -> Result<usize, Failure> {
    S::columns().iter().position(|own| own == column).ok_or_else(|| Failure::missing("column of this name in the row", &sea_query::Iden::to_string(column)))
}

/// A cell of the same kind as `cell` and another value.
pub(crate) fn altered(cell: &Cell) -> Result<Cell, Failure> {
    Ok(match cell {
        Cell::Id(_) | Cell::Absent(Kind::Id) => Cell::Id(id::issue()),
        Cell::Time(time) => Cell::Time(time.checked_add(1).ok_or_else(|| Failure::overflow("the time after this one"))?),
        Cell::Int(number) => Cell::Int(number.checked_add(1).ok_or_else(|| Failure::overflow("the number after this one"))?),
        Cell::Flag(flag) => Cell::Flag(!flag),
        Cell::Text(text) => Cell::Text(format!("{text}x")),
        Cell::Bytes(bytes) => {
            let mut longer = bytes.clone();
            longer.push(1);
            Cell::Bytes(longer)
        }
        Cell::Leaf(leaf) => {
            let mut flipped = *leaf;
            for byte in &mut flipped {
                *byte = !*byte;
            }
            Cell::Leaf(flipped)
        }
        Cell::Absent(Kind::Time) => Cell::Time(1),
        Cell::Absent(Kind::Int) => Cell::Int(1),
        Cell::Absent(Kind::Flag) => Cell::Flag(true),
        Cell::Absent(Kind::Text) => Cell::Text(String::from("x")),
        Cell::Absent(Kind::Bytes) => Cell::Bytes(vec![1]),
        Cell::Absent(Kind::Leaf) => Cell::Leaf([1; 32]),
    })
}

impl Attacker {
    pub(crate) async fn connect(url: &str) -> Result<Self, Failure> {
        Ok(Self { pool: PgPoolOptions::new().max_connections(2).connect(url).await? })
    }

    async fn execute(&self, sql: String, values: Vec<Value>) -> Result<Landed, Failure> {
        let mut query = sqlx::query(engine::store::Prepared::checked(sql.clone()));
        for value in values {
            query = Param::of(value)?.bind(query);
        }
        match query.execute(&self.pool).await {
            Ok(done) if done.rows_affected() == 1 => Ok(Landed::Accepted),
            Ok(done) => Err(Failure::unequal("the rows the statement touched", &1_i32, &done.rows_affected()).within(&sql)),
            Err(sqlx::Error::Database(refused)) => Ok(Landed::Refused(format!("{:?} {}", refused.code(), refused.message()))),
            Err(other) => Err(Failure::from(other)),
        }
    }

    /// The condition that holds of the row whose cells are `cells`, and of no other.
    fn is_row<S: Stored>(cells: &[Cell]) -> Condition {
        let mut condition = Condition::all();
        for (column, cell) in S::columns().into_iter().zip(cells) {
            condition = match cell {
                Cell::Absent(_) => condition.add(Expr::col(column).is_null()),
                Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => {
                    condition.add(Expr::col(column).eq(Expr::val(cell.clone().value())))
                }
            };
        }
        condition
    }

    /// The tag the row of `cells` carries now: what a copy of the row can carry, since the attacker holds no wall key (design.md E4).
    pub(crate) async fn tag_of<S: Stored>(&self, cells: &[Cell]) -> Result<Cell, Failure> {
        let table = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", "its create statement"))?;
        let (sql, values) = Query::select().column(RowColumn::Tag).from(table).cond_where(Self::is_row::<S>(cells)).limit(1).build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let found = query.fetch_one(&self.pool).await?;
        let bytes = found.try_get::<Vec<u8>, usize>(0)?;
        let leaf: [u8; 32] = bytes.try_into().map_err(|wrong: Vec<u8>| Failure::unequal("the bytes of a row tag", &32_i32, &wrong.len()))?;
        Ok(Cell::Leaf(leaf))
    }

    /// Insert the row of `cells`, carrying `tag`, into the table of `S`.
    pub(crate) async fn insert<S: Stored>(&self, cells: &[Cell], tag: &Cell) -> Result<Landed, Failure> {
        let table = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", "its create statement"))?;
        // The attacker holds no wall key: the tag is one a row of the wall carries, or one of his own (design.md E4).
        let mut values: Vec<Expr> = cells.iter().map(|cell| Expr::val(cell.clone().value())).collect();
        values.push(Expr::val(tag.clone().value()));
        let mut insert = Query::insert();
        let _into = insert.into_table(table).columns(S::columns().into_iter().map(sea_query::IntoIden::into_iden).chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]));
        let _valued = insert.values(values)?;
        let (sql, values) = insert.build(PostgresQueryBuilder);
        self.execute(sql, values.0).await
    }

    /// Remove the row of `cells` from the table of `S`.
    pub(crate) async fn remove<S: Stored>(&self, cells: &[Cell]) -> Result<Landed, Failure> {
        let table = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", "its create statement"))?;
        let (sql, values) = Query::delete().from_table(table).cond_where(Self::is_row::<S>(cells)).build(PostgresQueryBuilder);
        self.execute(sql, values.0).await
    }

    /// Set the cell at `at` of the row of `cells` to `to`.
    pub(crate) async fn set<S: Stored>(&self, cells: &[Cell], at: usize, to: &Cell) -> Result<Landed, Failure> {
        let table = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", "its create statement"))?;
        let column = S::columns().get(at).ok_or_else(|| Failure::missing("column at this place", &at))?.clone();
        let (sql, values) =
            Query::update().table(table).value(column, Expr::val(to.clone().value())).cond_where(Self::is_row::<S>(cells)).build(PostgresQueryBuilder);
        self.execute(sql, values.0).await
    }
}

use sea_query::{Alias, Table};
use sqlx::Row;

/// What a superuser can do to the schema itself: take every key, reference and check from every table, so the seal is the
/// only defense left (core-rules.md, bar 6: "a write that went around the engine is named by the seal").
impl Attacker {
    /// The constraints of `kind` in the schema, each with the table it is on.
    async fn constraints_of(&self, kind: &str) -> Result<Vec<(String, String)>, Failure> {
        let (sql, values) = Query::select()
            .columns([Alias::new("table_name"), Alias::new("constraint_name")])
            .from((Alias::new("information_schema"), Alias::new("table_constraints")))
            .and_where(Expr::col(Alias::new("table_schema")).eq("public"))
            .and_where(Expr::col(Alias::new("constraint_type")).eq(kind))
            .and_where(Expr::col(Alias::new("constraint_name")).not_like("%_not_null"))
            .build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let found = query.fetch_all(&self.pool).await?;
        found.iter().map(|row| Ok((row.try_get::<String, usize>(0)?, row.try_get::<String, usize>(1)?))).collect()
    }

    /// Every reference, then every unique key, primary key and check of every table dropped; how many.
    pub(crate) async fn drop_every_constraint(&self) -> Result<usize, Failure> {
        let mut dropped = 0_usize;
        for kind in ["FOREIGN KEY", "UNIQUE", "PRIMARY KEY", "CHECK"] {
            for (table, name) in self.constraints_of(kind).await? {
                let sql = Table::alter().table(Alias::new(table.as_str())).drop_constraint(Alias::new(name.as_str())).build(PostgresQueryBuilder);
                match self.execute_any(sql, Vec::new()).await? {
                    Landed::Refused(why) => return Err(Failure::unequal("the drop of this constraint on this table", &Landed::Accepted, &why).within(&(name, table))),
                    Landed::Accepted => dropped = dropped.checked_add(1).ok_or_else(|| Failure::overflow("the count of constraints dropped"))?,
                }
            }
        }
        Ok(dropped)
    }

    /// A statement that touches no particular row count: a change of the schema.
    async fn execute_any(&self, sql: String, values: Vec<Value>) -> Result<Landed, Failure> {
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values {
            query = Param::of(value)?.bind(query);
        }
        match query.execute(&self.pool).await {
            Ok(_done) => Ok(Landed::Accepted),
            Err(sqlx::Error::Database(refused)) => Ok(Landed::Refused(format!("{:?} {}", refused.code(), refused.message()))),
            Err(other) => Err(Failure::from(other)),
        }
    }
}
