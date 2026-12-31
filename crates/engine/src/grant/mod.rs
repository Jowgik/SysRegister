//! Grants (docs/design.md, 4.5 and E2; founder-rulings.md: "An approval is an act of an operation the approver holds a grant
//! for; its act node records the grant used"). A grant names an operation. An act needs the grant for the operation it
//! calls; grants of other operations are not implied and not required.
//!
//! A grant node is a node with one row of the `grant_nodes` table beside it, naming the operation it grants as a number (the
//! one table of `operation::Operation`), so a grant node is found by a key and no text is matched. An agent holds the grant
//! while it is a current member of the grant node; a revoke is a leave, so an act that ran before it stays valid.
//!
//! The gate is one pure function over what the writer holds (`decide`), and its answer, `Decision`, is made only by it:
//! `Act::begin` takes a `Decision`, so an act with no decision cannot be built. No act is exempt. The wall's first act is its
//! founding act (`Operation::Found`): it begins the grant nodes of its first agent, and the gate reads those, in that act
//! itself, as the grant the founding act used. Founding is allowed only while the wall holds no grant node at all.

pub mod call;
pub mod calling;
mod calling_called;
pub mod clause;
pub mod clause_part;
pub mod created;
mod created_within;
pub mod decision;
mod expanding;
mod gate;
pub mod grant_nodes;
pub mod grantable;
pub mod held;
mod held_scope;
pub mod naming;
mod naming_building;
mod naming_hash;
pub mod opens;
pub mod personal;
pub mod reach;
mod reaching;
pub mod read_gate;
pub mod read_grant;
pub mod read_scope;
pub mod refusal;
pub mod request;
mod resolving;
pub mod role_operations;
pub mod row;
mod row_stored;
pub mod scope;
pub mod scope_bytes;
mod scope_judge;
mod scope_narrower;

pub use call::Call;
pub use calling::Calling;
pub use clause::Clause;
pub use clause_part::ClausePart;
pub use created::Created;
pub use decision::Decision;
pub use grant_nodes::GrantNodes;
pub use grantable::operations;
pub use naming::Naming;
pub use opens::Opens;
pub use personal::Personal;
pub use reach::Reach;
pub(crate) use read_gate::decide_read;
pub use read_grant::ReadGrant;
pub use read_scope::ReadScope;
pub use request::Request;
pub use role_operations::permits as role_permits;
pub use row::Row;
pub use scope::Clauses;
pub use scope_bytes::ClauseCase;
