//! An agent of a wall as its record holds it: the keys that sign as it and the grants it was given (docs/defects.md row 140). An agent
//! acts and reads by its grants: a grant node is a role, held while the agent is a member of it, so an agent is suspended by the act that
//! takes it out of every grant node it holds (Leave), enabled again by the act that joins it to them (Join), and removed by the same leave
//! with the end of every key it has (`EndKey`), each an act of the wall's own acts route under the grant of its operation (ADR 0009: "The
//! routes need no new one"). This read names the nodes and the keys those acts name.

mod bodies;
mod route;

pub use bodies::{AgentGrantAnswer, AgentKeyAnswer, AgentKeysAnswer};
