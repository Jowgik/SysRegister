//! The kinds of a wall in memory: the one version in force of each kind name, rebuilt from the wall's declaration rows alone
//! (`restored`) and grown by one declaration at a time (`declared`), each judged against the one in force before it is held.
//! The writer reads them as it reads the rest of its memory, in its turn, and never from the database (design.md section 8).
//! A kind version is numbered by the one before it (`record::version`), so the next version of a kind is the one in force plus
//! one and a declaration of any other is refused.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod began;
pub mod declared;
mod declared_attributes;
pub mod held;
pub mod held_facts;
pub mod held_kind;
pub mod held_state;
pub mod held_value;
pub mod judged_under;
pub mod kept;
pub mod life;
mod links_of;
pub mod moved;
mod node_kind;
mod project_after;
mod resolved;
mod restored;
mod sensitive_attributes;
mod settled;
pub mod standing;
mod startable;
pub mod state_of;
pub mod stating;
mod stating_checks;
pub mod subject;
mod subject_context;
pub mod unit_facts;
pub mod wall_kinds;

pub use began::Began;
pub use held::Held;
pub use held_facts::HeldFacts;
pub use held_kind::HeldKind;
pub use held_state::HeldState;
pub use held_value::HeldValue;
pub use judged_under::JudgedUnder;
pub use kept::Kept;
pub use life::Life;
pub use standing::Standing;
pub use state_of::StateOf;
pub use stating::Stating;
pub use subject::Subject;
pub use unit_facts::UnitFacts;
pub use wall_kinds::WallKinds;
