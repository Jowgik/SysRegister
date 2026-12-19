//! The answer of a wall's export (`GET /v1/walls/{wall}/exports/{through}`, `serve::export`), declared once here so the front that
//! answers it and a verifier that reads it hold one definition (V2). The route takes its format from one place, its query: none, or
//! `format=1`, is format 1, the dump to plain Postgres as `serve::export` documents it, answered as it was before format 2 existed;
//! `format=2` is format 2; any other query is refused `QueryValueWrong` (JG1563). The query is part of the target the proof signs.
//!
//! # The format, version 2
//!
//! Format 2 is format 1 (`statements`, the same statements for the same reader and act) and the wall's signed history through the
//! act `through` (`history`, `HistoryAnswer`), read from the wall's own rows and the head store through the engine's typed readers
//! (`Walls::stored_chain`, `Walls::signed_head`, `engine::recorded::Record::read`, `Walls::select`); nothing of it is computed by the
//! front.
//!
//! - `blocks`: every block of the wall numbered 1 to `through`, in order, as stored (`BlockAnswer`): its number, the head before,
//!   the wall's root after its commit, each sealed table's count of leaves and Merkle root of them, and its head. A block that seals
//!   no transaction of `transactions` seals a repeated refusal.
//! - `heads`: every head the sealer signed at a number from 1 to `through`, in order (`HeadAnswer`), each checked against the
//!   sealer's key before it is given (`SignedHead::held_at`); a number the head store holds no head at yet has none here, so the
//!   blocks after the last signed head are vouched for by the chain alone until the sealer signs them.
//! - `transactions`: every transaction a block numbered 1 to `through` seals, applied or refused, in the order of its block: its
//!   id, its block's number, its trigger, the hash of the command its trigger's claim signs (`trigger::claim::Claim::payload`, the
//!   origin's signature is over it, design.md E1) and the transaction's leaf, the one leaf of its block's transactions entry.
//!
//! What format 2 leaves out: no command's bytes and no command body. A written body's command row still stores sensitive values
//! as plaintext (docs/defects.md row 119), so a command body is not exported until row 119 is fixed; the command hash is exported
//! in its place. A sensitive value stays as format 1 writes it: ciphertext as stored for every reader but the service role
//! (design.md section 10); the leaves are over ciphertext. The leaves of each table of a block are not listed one by one: a
//! block gives each table's count and root, and a transaction its own leaf.

pub mod dump;
pub mod format;
mod format_parsing;
mod history_shaping;

pub use dump::{ExportDumpAnswer, HistoryAnswer, SealedTransactionAnswer};
pub use format::{FORMAT, Format};
