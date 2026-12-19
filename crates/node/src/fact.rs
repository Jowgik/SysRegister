//! A fact of a node (founder-rulings.md#atoms-and-units, 2026-11-12: "not checked fails my enforced test."; "no, fix it.
//! everything must be typed sealed and hased."): an attribute and a value. The node atom's types are generic over the checked
//! fact, which only the writer's declaration check makes (founder-rulings.md, Decided 2026-11-15d, (6); founder-rulings.md#identity-agent-permission:
//! "no runtime. all must be typed."): the check is the engine's wall writer's (design.md section 6, step 5: "Unit checks:
//! type, limits, sides | Wall writer"), above this crate, so this crate names no checked type and makes none. It states by
//! `Checked` what it reads of the fact a node states, and nothing in it makes one. What a caller asks a node to state is an
//! `Ask`, as stated and unchecked; the writer turns each into its checked fact by the one check, or refuses. There is no case
//! that holds another unit's id, so a relation can never be a fact (founder-rulings.md#place: "relation facts. no such thing
//! in a unit"). The value's bytes are the one encoding (`base::fact::FactValue::encode`), a number's included.

pub mod ask;
mod ask_bytes;
pub mod checked;
pub mod decision;
pub mod statement;
mod statement_fields;

pub use ask::{Ask, AskCase};
pub use checked::Checked;
pub use decision::Decision;
pub use statement::Statement;
