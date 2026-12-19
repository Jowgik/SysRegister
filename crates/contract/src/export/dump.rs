//! Is the answer of a wall's export.

use crate::anchored::{BlockAnswer, HeadAnswer};
use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// `GET /v1/walls/{wall}/exports/{through}`: the wall's dump to plain Postgres (format 1, `serve::export`) and, in format 2, its
    /// signed history through the same act (this module's documentation).
    ExportDumpAnswer {
        wall: String => Kind::Id,
        through: i64 => Kind::Integer("the act of the wall's sequence the dump is read through: every applied act at or before it, none after"),
        format: i64 => Kind::Integer("the dump's format version, 1 or 2, as the query asked"),
        statements: Vec<String> => Kind::TextList("one Postgres statement, without its closing semicolon; the dump file is each followed by a semicolon and a newline, in order"),
        #[serde(skip_serializing_if = "Option::is_none")]
        history: Option<HistoryAnswer> => Kind::Optional(HistoryAnswer::schema),
    }

    /// The wall's signed history through the dump's act, format 2 only.
    HistoryAnswer {
        blocks: Vec<BlockAnswer> => Kind::List(BlockAnswer::schema),
        heads: Vec<HeadAnswer> => Kind::List(HeadAnswer::schema),
        transactions: Vec<SealedTransactionAnswer> => Kind::List(SealedTransactionAnswer::schema),
    }

    /// One transaction a block of the history seals.
    SealedTransactionAnswer {
        id: String => Kind::Id,
        sequence: i64 => Kind::Integer("the number of the block that seals the transaction"),
        trigger: String => Kind::Id,
        command: String => Kind::Base64("the hash of the command the trigger's claim signs, 32 bytes"),
        leaf: String => Kind::Base64("the transaction's leaf, 32 bytes"),
    }
}
