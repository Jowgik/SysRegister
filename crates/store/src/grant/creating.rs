//! Creates the grant nodes table.


crate::schema!(GrantNodes = 7 => "grant_nodes" => "The grant nodes table: the operation each grant node grants."; step GrantNodes = 35, Record, Compatible, "grant nodes", || Statement::Create(Box::new(tagged(<GrantRow>::table()))));

use crate::grant::names::{Column, Constraint};
use crate::node::Column as NodeColumn;
use crate::stored::Kind;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

/// The table's own statements, each a step of the schema.
impl Column {
    /// The grant nodes table: its row type is the engine's (`engine::grant::Row`), which no atom names.
    #[must_use]
    pub fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Node))
            .col(Kind::Int.column(Column::Operation))
            .col(Kind::Bytes.column(Column::Scope));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Node));
        let _node = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Node))
                .from(Column::Table, (Column::Wall, Column::Node))
                .to(NodeColumn::Table, (NodeColumn::Wall, NodeColumn::Id)),
        );
        table.to_owned()
    }
}
