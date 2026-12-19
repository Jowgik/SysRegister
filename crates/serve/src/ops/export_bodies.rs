//! What the export route answers on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// One kind's table in an export.
    ExportKindAnswer {
        kind: String => Kind::Text("the kind's name"),
        table: String => Kind::Text("the table that holds the kind's current rows"),
        history_table as "historyTable": String => Kind::Text("the table that holds the kind's version history"),
        rows: i64 => Kind::Integer("how many current rows the kind holds"),
    }

    /// `POST /v1/walls/{wall}/exports`: the export to plain Postgres (`crate::export`): `download` is the address of
    /// `GET /v1/walls/{wall}/exports/{through}`, which makes the dump when it is asked; nothing is kept.
    ExportAnswer {
        id: String => Kind::Id,
        made_at as "madeAt": String => Kind::Text("ISO 8601 UTC time the export was made"),
        tables: Vec<ExportKindAnswer> => Kind::List(ExportKindAnswer::schema),
        download: String => Kind::Text("where the export file downloads from"),
    }
}
