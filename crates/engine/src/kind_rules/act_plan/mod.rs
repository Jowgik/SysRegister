//! What the judge reads of an act (design.md section 6, steps 5 to 7): the units and nodes the act touches with the kind and
//! version each is pinned to, the state steps it takes, the legs of value it moves and the nodes of each membership kind as
//! they stand after it. Built by `ActPlan::of` from the act's content and the writer's memory, in the writer's turn, so the judge
//! reads no database; a test builds the same value part by part.
//!
//! A unit holds the kind it is realized under as a property of its own, in its start row (`record::start::Under`): the kind's name and its version. A
//! unit the act starts or changes, by a fact or by a path, that is pinned to no kind is refused by the judge (`UnitWithoutKind`), and
//! one pinned to a name or a version no kind in force has is refused `UnitOfNoKindInForce`, so no unit the act changes passes unjudged.
//!
//! A unit with its own mod of its kind (founder-rulings.md, 2026-11-19, "do A": "in the unit's kind property: kind, version and the
//! unit's mod together, in its start row") is held to the kind as its mod modifies it in every act, its start and every later one:
//! its pin is its kind property (`Under`), read from its start row by the writer's memory, and every rule the plan and
//! the judge read of its kind is read through `modding`, so no rule of the kind in force reaches a modded unit around its mod.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod acting;
mod adding;
pub mod after_act;
pub mod asserted_by;
pub mod block;
pub mod blocks;
mod content;
mod content_edits;
mod counting;
pub mod data_step;
pub mod declarer;
pub mod edit;
mod effects;
pub mod entrance;
mod facts_asked;
mod given;
pub mod heard;
mod in_force;
pub mod in_measure;
pub mod indexed;
pub mod laid;
pub mod landed;
pub mod leaving;
mod listed;
pub mod marked;
mod member_held;
mod modded_kind;
mod nesting_judged;
mod nests;
pub mod moved;
mod node_facts;
mod node_now;
mod nodes_after;
pub mod parts;
mod peers;
pub mod pinning;
pub mod seen;
pub mod signed;
pub mod standing;
mod state;
mod state_attribute;
mod state_in;
pub mod stated;
pub mod stating;
mod telling;
pub mod told;
mod unit_changed;
mod unit_facts;
pub mod unopened;

pub use acting::Acting;
pub use asserted_by::AssertedBy;
pub use block::Block;
pub use blocks::Blocks;
pub use data_step::{DataStep, Reached};
pub use declarer::Declarer;
pub use edit::Edit;
pub use entrance::Entrance;
pub use heard::Heard;
pub(crate) use in_force::within;
pub use in_measure::InMeasure;
pub use indexed::Indexed;
pub use laid::Laid;
pub use landed::Landed;
pub use leaving::Leaving;
pub use marked::Marked;
pub use modded_kind::modding;
pub use moved::Moved;
pub use parts::ActPlan;
pub use pinning::Pinning;
pub use record::start::Under;
pub use seen::Seen;
pub use signed::Signed;
pub use standing::Standing;
pub use stated::Stated;
pub use stating::Stating;
pub use told::Told;
pub use unopened::Unopened;
