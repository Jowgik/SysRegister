//! States the steps that build the key service's database.

use crate::keys::columns::{DestroyedColumn, ValueKeyColumn, WallKeyColumn};
use crate::keys::key_store::KeyStore;
use crate::migrate::Compat;
use sea_query::{ForeignKey, Index, PostgresQueryBuilder, Table, TableCreateStatement};
use sqlx::migrate::Migration;
use store::stored::Kind;

/// The key service's step that gives the recorded migration row its verdict column; every step before it states Compatible.
const VERDICT: i64 = 4;

impl KeyStore {
    /// The steps of the key service's database, as migrations, without the migrator that runs them (`migrator`); a caller
    /// that must run them goes through `Walls::apply`, the one door. A step the database holds and this list does not is worked
    /// beside unless it is marked breaking (`Compat`, read by `migrate::applied`). This list states `Compatible` for
    /// every step, and the verdict column step records that for each row (`VERDICT`).
    #[must_use]
    pub fn migrations() -> Vec<Migration> {
        let mut keys = Table::create();
        let _keys = keys
            .table(WallKeyColumn::Table)
            .col(Kind::Id.column(WallKeyColumn::Wall))
            .col(Kind::Leaf.column(WallKeyColumn::Secret))
            .primary_key(Index::create().col(WallKeyColumn::Wall));
        let mut destroyed = Table::create();
        let _destroyed = destroyed
            .table(DestroyedColumn::Table)
            .col(Kind::Id.column(DestroyedColumn::Wall))
            .primary_key(Index::create().col(DestroyedColumn::Wall))
            .foreign_key(ForeignKey::create().from(DestroyedColumn::Table, DestroyedColumn::Wall).to(WallKeyColumn::Table, WallKeyColumn::Wall));
        // The personal values' data keys, one row each, wrapped under the wall's wrapping key: the key store's own database, never
        // the record's. Erasure deletes the row; a value with no row has no open path.
        let mut values = Table::create();
        let _values = values
            .table(ValueKeyColumn::Table)
            .col(Kind::Id.column(ValueKeyColumn::Wall))
            .col(Kind::Bytes.column(ValueKeyColumn::Value))
            .col(Kind::Bytes.column(ValueKeyColumn::Wrapped))
            .primary_key(Index::create().col(ValueKeyColumn::Wall).col(ValueKeyColumn::Value))
            .foreign_key(ForeignKey::create().from(ValueKeyColumn::Table, ValueKeyColumn::Wall).to(WallKeyColumn::Table, WallKeyColumn::Wall));
        let step = |number: i64, description: &'static str, table: &TableCreateStatement| {
            Compat::Compatible.recorded_from(number, description, table.build(PostgresQueryBuilder), VERDICT)
        };
        vec![
            step(1, "wall keys", &keys),
            step(2, "wall keys destroyed", &destroyed),
            step(3, "personal value keys", &values),
            Compat::column_step(VERDICT, "migration verdict", [(1, Compat::Compatible), (2, Compat::Compatible), (3, Compat::Compatible)]),
        ]
    }
}
