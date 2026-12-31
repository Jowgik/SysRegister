//! A rule among values is a value: (left operand, operator, right operand), declared as data and checked when it is declared
//! (the operator must apply to the operands' type) and again each time it judges an act. The operators are the closed set of
//! `Operator`; a new rule is a new rule value, never new code. The one door to a rule is `Rule::declared`, for a rule over a unit
//! and for a rule over a node and its members alike: one type, one door. An operand is a fact of the unit, of a member or of the
//! node, the count of the node's members, the sum, minimum or maximum of a fact over them (filtered by member kind and state), a
//! stated value or the act's time. The judge of the kinds calls `Rule::check` with a `Context`.

pub mod acts;
mod admits;
mod apart;
pub mod balance;
mod between;
mod bytes;
mod check;
pub mod condition;
pub mod context;
pub mod crowd;
pub mod declared;
pub mod earlier;
pub mod filter;
pub mod fold;
mod folded;
pub mod headcount;
mod held_by;
pub mod holder;
pub mod holdings;
mod judge;
pub mod judged;
mod keyed;
pub mod member;
mod members;
pub mod node;
pub mod node_member;
pub mod operand;
mod operand_made;
mod operand_type;
pub mod operator;
mod reads_members;
mod reads_peer;
mod related;
pub mod relation;
mod resolve;
pub mod seated;
pub mod sides;
mod sides_of;
mod span_made;
pub mod span_type;
mod taken;
mod typed;
mod value_type;

pub use acts::Acts;
pub use balance::Balance;
pub use condition::{Condition, ConditionCase};
pub use context::Context;
pub use crowd::Crowd;
pub use declared::Rule;
pub use earlier::Earlier;
pub use filter::Filter;
pub use fold::Fold;
pub use headcount::Headcount;
pub use holder::Holder;
pub use holdings::Holdings;
pub use judged::Judged;
pub use member::Member;
pub use node::Node;
pub use node_member::NodeMember;
pub use operand::{Operand, OperandCase};
pub use operator::Operator;
pub use relation::Relation;
pub use seated::Seated;
pub use sides::Sides;
pub use span_type::SpanType;
