//! The roster: who is a member of which node now, held as the memberships' own numbers say it (docs/design.md, section 3: "a
//! sequence per (node, member), the node's count after it. Current members and count are keyed reads."). For each (node,
//! member) the roster holds the sequence of its last row and its step, join or leave; for each node, the place of its last
//! row and its count after it. A roster is a result, never a source (SSOT): the rows of the memberships are the one home, and
//! a roster is made from the last row of each (node, member) and of each node, never from a scan of their history.
//!
//! The roster numbers a request's changes (`admit`): a join of a current member, or a leave of one that is not, is refused,
//! and the numbers it gives are the next sequence of the (node, member), the next place of the node and the count after.
//! `absorb` then takes the numbered changes in, and refuses any that does not follow what the roster holds.

mod absorb;
mod admit;
pub mod counted;
pub mod held;
pub mod joined;
mod latest;
pub mod nesting;
mod numbers;
mod set_of;
pub mod standing;
pub mod stood;
pub mod tally;

pub use counted::Counted;
pub use held::Roster;
pub use joined::Joined;
pub use nesting::Nesting;
pub use standing::Standing;
pub use stood::Stood;
pub use tally::Tally;
