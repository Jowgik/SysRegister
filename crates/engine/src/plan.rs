//! The plan of one command (core-rules.md, bars 4, 5 and 7): every row a command writes, built and checked by the units' own
//! pure functions before any insert. It reads only the writer's memory (design.md section 8: "Decisions read memory, never
//! the database."): the starts it names, a unit's last version, a holding, the declarations, the origin keys, the nodes and the
//! atoms a membership names, and then returns the whole set of rows or the one refusal that stops it. Nothing is inserted
//! here, so a refusal leaves nothing to take back.

pub mod admitted;
mod admitting;
pub mod bounded;
pub mod build;
mod derived;
pub mod effect_of;
pub mod group;
mod handed;
mod kept;
mod link_targets;
pub mod node_held;
pub mod nodes_held;
mod put_into;
mod requires;
mod restated;
mod sealed_facts;
mod terms_for;
pub mod whole;
pub mod yours;

pub use admitted::Admitted;
pub use bounded::Bounded;
pub use group::Group;
pub use node_held::NodeHeld;
pub use nodes_held::{Chained, NodesHeld};
pub use whole::Plan;
