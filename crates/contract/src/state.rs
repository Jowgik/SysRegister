//! The state every wall the front or the `jowgik` command founds states its units by: its one attribute, every state and role
//! name its kinds use, each written once, and the declaration of a text attribute with the widest length a text takes.

pub mod attribute;
pub mod declaring;
pub mod state_name;
pub mod stating;

pub use attribute::STATE;
pub use declaring::{declared, declared_id, declared_secret};
pub use state_name::State;
pub use stating::id;
