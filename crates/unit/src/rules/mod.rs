//! A rule a kind declares, written to and read back from a kind's body (founder, 2026-11-17: "we define set of generic
//! operations allowed. the kinds and values will be only compared."; "but, we can't keep adding rules. that's the vertical trap
//! we fell with jowgik core and loopency."). The rule itself, its operators and its judgement are the operators crate's, held
//! once there (SSOT), and so is its encoding as bytes (`base::codec::Part for Rule`), so Entity and Operation write a rule the same way.
//! Reading a rule back goes through `Rule::declared`, so a body that names a rule no operator can judge is refused as the
//! declaration would be.

mod bytes;
mod declaring;
pub mod held;
mod judging;
mod node_described;
pub mod over;
mod unit_described;

pub use held::Rules;
pub use over::Over;
