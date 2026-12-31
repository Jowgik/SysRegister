//! The request log (defects row 142; ADR 0005): each request a proof proved, one line under the wall that proof proved, kept outside
//! the sealed record. A line is appended and read back, never changed or removed: the store offers no update and no delete
//! (core-rules.md bar 1), and no line is removed for its age. A line holds what the front saw of the request (its id, its method and
//! route, its status, how long the front took, the agent and key the proof proved, the client its `user-agent` header named and the
//! use of the key's limit in its second) and the database's time it was kept at. Row security holds each line to its wall
//! (`policy::secured`), as every table's rows.
//!
//! The table is no `Table` of `table.rs`: no commit writes a leaf in it, and a `Table` adds its count and its root to the blocks
//! table's own statement, a step already released. Its name has its one home in `table::Unsealed::RequestLog`, so its create step is a
//! `step!` marker without a table part; the store's `RequestLine` names the row type the generated line builds.

crate::step!(RequestLog = 57, Outside, Compatible, "request log", || Statement::Create(Box::new(tagged(<store::request_log::RequestLine>::table()))));

pub mod client;
pub mod head;
pub mod names;
pub mod request;
pub mod row;
pub mod used;

pub use client::Client;
pub use head::Head;
pub use names::RequestColumn;
pub use request::Request;
pub use row::RequestLine;
pub use used::Used;
