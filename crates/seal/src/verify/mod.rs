//! Verifying (founder-rulings.md#hash-and-seal: "if it's tempared, we have to show it's
//! tempered"): the blocks as stored, the leaves the database's rows recompute to, and the last published head, compared;
//! every disagreement is a typed finding, and exactly the attacked commits are named. An intact record gives no finding
//! and a report that says how many blocks and commits it checked, so "nothing found" is never a silent answer.
//!
//! How a finding is told apart:
//! - A block is *changed* when its head is not the head of its own fields, or its wall is another, or the block after it
//!   (itself intact) carries a previous head other than this block's, or its number is below the number its place needs,
//!   or the published head for its number differs.
//! - Blocks *removed* are the numbers missing between two blocks when the later one's previous head is not the earlier
//!   one's; a *sequence gap* is the same numbers missing when the later block's previous head does follow the earlier
//!   one's (the chain was relinked and only the numbers show it).
//! - A *tail removed* is the numbers above the last stored block up to the published number.
//! - A block named changed is not compared with the rows, since what it holds is not trusted; a block removed has
//!   nothing to compare.
//! - Against an intact block, a table whose recomputed leaf count is below the block's lost rows, above it gained rows,
//!   and with the same count but another root, or a row whose fields give another leaf than the one it states, has a
//!   *changed* row; the block holds a root, so which row of the table changed is for the engine to read from its stored
//!   leaf column.
//! - A row whose unit refuses its fields gives no leaf: its table is named *refused*, with the refusal's code, and is not
//!   counted or rooted, since no leaf of it is made up.
//! - A row that follows a row that was removed (a later version of a unit whose version before it is gone) cannot be
//!   recomputed: its table is named *unverifiable*, and is not counted or rooted, since its stated leaf is not trusted.
//! - Rows of a commit no block covers, and no removal or removed tail explains, are a commit not sealed.
//! - Rows of a transaction no block names are a transaction not sealed, named by its id: no number is made up for it.
//!
//! The data the checks read is a `Chain`: a wall's blocks as stored, unchecked (`Stored`). Each check is a method of it.
//! `Chain::intact` is the one way to a verified chain: it gives `Verdict::Intact` holding the blocks as `Block`s, the type
//! a writer resumes from (`Tip::after`), or `Verdict::Tampered` with the report.

pub mod at;
pub mod chain;
mod chain_alone;
pub mod compare;
pub mod compared;
pub mod finding;
pub mod included;
pub mod intact;
pub mod observed;
mod ordered;
pub mod recount;
pub mod report;
mod rows;
pub mod run;
pub mod verdict;
pub mod walk;
pub mod walked;

pub use at::At;
pub use chain::Chain;
pub use compared::Compared;
pub use finding::Finding;
pub use included::Included;
pub use intact::Intact;
pub use observed::Observed;
pub use recount::{Following, Recount, Stated};
pub use report::Report;
pub use run::Run;
pub use verdict::Verdict;
pub use walked::Walked;
