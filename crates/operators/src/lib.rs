//! The generic comparison operators (founder, 2026-11-17: "we can't keep adding rules. that's the vertical trap we fell with
//! jowgik core and loopency. we must keep the rules generic"; "we define set of generic operations allowed. the kinds and
//! values will be only compared."): a closed set, each operator defined per data type the base crate's cells carry, and a rule
//! among values written as data, `(left operand, operator, right operand)`.
//!
//! - `compare`: `equal`, `not_equal`, `less_than`, `less_than_or_equal`, `greater_than`, `greater_than_or_equal`, `between`,
//!   over the types of the two closed traits `Equatable` and `Ordered`: an operator a type does not take does not compile.
//! - `span`: `overlaps`, `disjoint`, `contains`, `contains_point`, `adjacent` over the half-open spans of time and of amounts,
//!   and `no_two_overlap` over a node's members.
//! - `rule`: the rule as a value, declared once (`Rule::declared`) and judged against the facts of a unit, of a member and the
//!   act's time (`Rule::check`); a rule over a node and its members is the same `Rule`, over a `Context::of_node`.
//!
//! No function here reads a clock, a store or a random number, and none changes an operand: the same operands give the same
//! outcome, every time.

pub mod compare;
pub mod outcome;
pub mod refusal;
pub mod rule;
mod sealed;
pub mod span;
pub mod value;
