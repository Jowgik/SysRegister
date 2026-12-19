//! The acts of every environment this front serves, totalled over a window (defects.md row 129): how many were made, accepted and refused,
//! by refusal code, by agent and by product. It is Jowgik's administration's read (design.md 8: "Jowgik holds admin privilege over every
//! organization"), on the portal's proof, as `GET /v1/platform/telemetry` is.
//!
//! The totals are folded from the one source of an act, its wall's own record, and no count is kept beside it. Each wall is read alone,
//! through its own writer, so every statement is held to that wall as a read of its own agents is: no statement reads two walls, and no
//! login or role that sees every wall is used. A page holds a number of environments, and a wall's acts are read in spans of a bounded
//! number of acts, so neither the answer nor what the front holds grows with the record. The platform wall itself is no product's
//! environment and is not among them.

mod answers;
pub mod asked;
pub mod placed;
mod route;
pub mod tally;
pub mod tallying;

pub use answers::{AgentOperationsAnswer, EnvironmentOperationsAnswer, OperationsAnswer, ProductOperationsAnswer};
