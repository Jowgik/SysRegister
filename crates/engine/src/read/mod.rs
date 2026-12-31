//! The read outside the engine (design.md E6, core-rules.md bars 6 and 8): the rows of one unit's table, held to conditions over
//! that table's own columns. A caller names the unit `S` and the conditions; the engine builds the statement itself, from the
//! unit's table and columns, and adds the predicate of the wall of the writer it serves. The type holds no join, no subquery and
//! no union, and a condition holds a value of the store's cells, never an expression, so a read cannot name another table, and
//! so cannot reach another wall's rows. A read is typed by its unit (`Read<S>`): a condition takes only a column of `S`'s own
//! (`Stored::Column`), and `Walls::select` and `Walls::count` take only a read of the unit they read, so neither a column of
//! another table nor a read made for another unit compiles.
//!
//! An as-of read is the same read with one more condition: a version stands at an instant when its act's system time is at or
//! before it (`Read::as_of`, offered only by the two version row types, which carry that time as a column of their own). A
//! table without an act time of its own (a unit's start, facts and holdings) is read as of an instant through the version
//! chain (`last_stood`): the visible versions are the prefix the chain had made by then, and the rows of the last visible
//! version are the state at that instant. The join is made in Rust, so the statement keeps no join, no subquery and no union.
//!
//! The business-date read (docs/design/business-date.md; founder-rulings.md, 2026-11-29, "D1") is `Walls::as_of_date`: it takes the
//! kind's marked date fact (`marker`), finds the wall's head at the date (`head_at`), selects the version in force at the date by one
//! rule for every wall (`dates_in_force`, `in_force`), proves the version's leaf in the block that sealed it, held under that head
//! (`Stood::on`, through `Claim` and `seal::verify::Included`), checks both blocks against the sealer's anchored heads, and answers the
//! state the chain prefix rebuilds (`State::rebuilt`), or the absence of a version (`Dated::Absent`). A date with no head is refused.

pub mod act_whole;
pub mod after_node;
pub mod anchored;
pub mod as_of;
pub mod business_date;
pub mod calls;
pub mod chosen;
pub mod claim;
pub mod commit;
pub mod committed;
pub mod dated;
pub mod dated_answer;
pub mod dated_fact;
pub mod dated_source;
pub mod dated_version;
pub mod dates_in_force;
#[cfg(test)]
mod fixture;
pub mod granted;
pub mod graph;
pub mod grants;
pub mod grants_page;
pub mod head;
pub mod history;
pub mod in_force;
pub mod joined;
pub mod last_stood;
pub mod marker;
pub mod prove_claim;
pub mod prove_stood;
pub mod rebuilt;
pub mod select;
pub mod state;
pub mod statement;
pub mod statement_line;
pub mod stood;
pub mod stored_marker;
pub mod table;
pub mod times;
pub mod version_proof;
pub mod whole_act;
pub mod within;
pub mod written;

pub use after_node::AfterNode;
pub use as_of::AsOf;
pub use calls::Call;
pub use chosen::Chosen;
pub use claim::Claim;
pub use commit::Commit;
pub use dated::dated;
pub use dated_answer::{Dated, Proven};
pub use dated_fact::DatedFact;
pub use dated_source::DatedSource;
pub use dated_version::InForce;
pub use dates_in_force::dates_in_force;
pub use granted::Granted;
pub use head::head_at;
pub use history::{HistoryBreak, HistoryBreakCase};
pub use in_force::in_force;
pub use last_stood::last_stood;
pub use marker::marker;
pub use state::State;
pub use statement_line::StatementLine;
pub use stood::Stood;
pub use table::{Condition, Read, Test};
pub use whole_act::{ActNode, ActWhole, Changed, Recorded, Sealing};
pub use written::Written;
