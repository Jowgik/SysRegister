//! The node membership kind (design.md section 3: "A node kind declares: member kinds and counts"). Count rules per state
//! (founder-rulings.md, 2026-11-17: "1. yes", "Count rules per state"; "4. yes", a count rule may read the member's own state):
//! for each state of the node kind and each state of its member kind, the node side declares how many such members a node holds
//! and the member side declares how many such nodes a member is in, each `Count`: at least N, at most N, between N and M, or
//! any. Every pair of states has both, declared by the developer, "any" included: a deterministic system has no may
//! (2026-11-17: "for a deterministic system, there's no may"), so no side of any state is left to a default, and `declared`
//! refuses a kind with one missing. A node's size is not bounded by one act (2026-11-17, "across acts"): a join checks the
//! upper bounds, which a node never passes; the lower bounds are checked where a node or member settles, at a state move, a
//! leave, and `admits`; what one act joins stays within the act ceiling (`Within::of`). The two optional connection rules
//! (2026-11-18, "yes. these makes sense"), each off until a developer sets it: pair uniqueness (`pairs_once`) and no duplicate
//! sets (`no_duplicate_nodes`). A node holds no role (founder, 2026-11-12: "remove them. role is a representation"), so
//! direction is by nesting (design.md section 3). A kind is `Flat` or `Nested`, a closed choice.

mod admits;
mod admits_kind;
mod body;
mod changed;
pub mod count;
mod count_bytes;
mod count_inside;
mod count_judging;
mod counting;
mod directed;
pub mod direction;
pub mod duplicates;
mod duplicates_settled;
mod held_after;
pub mod judged;
pub mod kind;
mod kind_declaring;
pub mod member_kinds;
pub mod node;
pub mod pairs;
mod pairs_settled;
mod ruling;
pub mod settling;
mod states_named;
pub mod stating;
mod stating_begun;
mod stating_building;
mod stating_declared;
pub mod top;

pub use count::Count;
pub use direction::Direction;
pub use duplicates::Duplicates;
pub use judged::Judged;
pub use kind::Membership;
pub use member_kinds::MemberKinds;
pub use node::{Member, Node};
pub use pairs::Pairs;
pub use settling::Settling;
pub use stating::Stating;
pub use top::{Top, TopCase};
