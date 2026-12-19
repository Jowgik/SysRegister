//! The units of a kind held to a query: a filter by fact, an order by one fact and a page (founder, 2026-11-27: "to build an app, what a
//! dev needs? create db, connect with be and show via fe"; a list a front end shows needs all three). It is the same route as the units
//! of a kind, `GET /v1/walls/{wall}/units`, with a second query pair `query={json}` after `kind={name}`; a request with no second pair is
//! `Front::units_of`, untouched. The proof signs the wall, the kind and the query's exact text under its own `Asked::Query`, so no read of
//! another kind, another query or the kind's plain list is this read.
//!
//! The rows are read only through the engine's typed read (`Walls::select` over a `Read` of one unit's table: the kind's starts, the
//! fact's rows, the units' versions). The engine's `Read` holds no order and no limit, so the filter, the order and the page are made in
//! Rust over those rows. A fact's current value is chosen as `store::declaration::fact::Lined::current` chooses it, which is the one home
//! of the rule: of each unit and attribute the line with the highest (unit version, line), none when that line retracts. A sensitive fact is
//! refused before any row is read (design.md section 10: its value is ciphertext), and a fact the kind does not describe is refused.

mod answer;
pub mod body;
pub mod condition;
mod current_of;
pub mod cursor;
mod described;
mod keyed;
pub mod op;
pub mod order_by;
mod parsing;
pub mod read;
mod route;
pub mod scalar;
mod scalar_of;
pub mod test;
mod tests_of;
pub mod typed;

pub use answer::QueriedAnswer;
pub use body::QueryBody;
pub use condition::Condition;
pub use cursor::Cursor;
pub(crate) use keyed::unkeyed;
pub use op::Op;
pub use order_by::OrderBy;
pub(crate) use parsing::QUERY;
pub use read::QueryRead;
pub use scalar::Scalar;
pub use test::Test;
pub use typed::Typed;
