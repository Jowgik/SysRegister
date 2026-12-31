//! The judge: one act against the kinds of its wall (design.md section 6, steps 5 to 7; section 12: "Correct: declared
//! invariants. Enforced: the same act"). `judge` is pure over what it is given and holds no fallback: every pin resolves to a
//! kind in force or the act is refused, every state step is one the kind names, every unit's legs sum to zero in the
//! measures its kind declares, and every node of a membership kind holds the exact counts of its design. The first rule the
//! act breaks is its cause, in this order: the pins, the checks each kind owns, the unique facts, the steps, the legs, the nodes.
//!
//! The one call the writer makes, after the act is decided and before its rows are written, is
//! `kinds.judge(&ActPlan::judged_under(content, memory, &judged, time)?)`, `judged` the kinds as the act's own case states them
//! (`JudgedUnder`, `Carries::judged_under`); its `Err` refuses the act with that cause, recorded as any refusal is. Every judgment here is a
//! method of the kinds it judges by (`WallKinds`, `JudgedUnder`) or of the judged mod (`Judged`).
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

mod blockers;
pub mod blocking;
mod carried_mod;
mod carry;
mod chained;
mod changing;
pub mod claim;
pub mod declared;
pub mod entry;
mod held_breaks;
pub mod holder;
mod inner_held;
pub mod judged;
mod judging;
pub mod legs;
pub mod mod_judged;
mod mod_of;
pub mod moved_to;
mod moving;
mod owned;
mod restated;
pub mod stepping;
mod steps;
mod suggesting;
mod unique;
mod unique_breaks;
pub mod unmodded;
pub mod unnamed;
pub mod verdict;

pub use claim::Claim;
pub use declared::Declared;
pub use holder::Holder;
pub use judged::Judged;
pub use mod_judged::ModJudged;
pub use stepping::Stepping;
pub use unmodded::Unmodded;
pub use unnamed::Unnamed;
