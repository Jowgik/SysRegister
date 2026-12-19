//! The transaction kind (the atomicity bar, docs/design/core-rules.md; founder-rulings.md#transaction,
//! rule 1: a transaction moves value, changes a fact, changes a membership, or any mix). A transaction kind names the
//! effects its transactions may have. A transaction of the kind has a reason, at least one part and only parts of those
//! effects, and it is applied only when every part is; when any part is refused the whole is refused and the refusal is that
//! part's own, the first in the order the parts were asked. There is no partial result: `decide` returns nothing or a
//! refusal, and no third case exists to return. It also names the attributes, each marked sensitive or not, the facts its
//! transactions may state, as an entity kind names the attributes of its unit's facts (founder, 2026-11-17: "every unit must
//! have a kind"; 2026-11-16: "unit is a realized atom with kinds properties"): a fact outside them is refused
//! `AttributeNotInKind`. A kind that allows no fact says so by naming none; the maker has no default.

pub mod atomicity;
mod body;
mod deciding;
pub mod effect;
pub mod kind;
pub mod part;

pub use atomicity::Atomicity;
pub use effect::Effect;
pub use kind::Transaction;
pub use part::Part;
