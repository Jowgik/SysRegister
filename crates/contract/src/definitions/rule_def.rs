//! The rules of a kind in the definitions file (ADR 0004; founder-rulings.md#atoms-and-units, 2026-12-01, "do it"; founder,
//! 2026-11-17: "we define set of generic operations allowed. the kinds and values will be only compared."): an entity or an agent
//! kind writes `"rules": [{"left": <operand>, "operator": <word>, "right": <operand>}]`. Each rule is made by the operators crate's
//! one door, `Rule::declared`, from its closed set of operators and operands, and handed to the kind's own door (`Stateful::ruled`),
//! so a rule written in the file is held to the checks the same rule made in Rust is held to, and the engine judges it at every
//! start and change of a unit of the kind. The file adds no operator, no operand and no check of its own.
//!
//! An operand reads the unit the act changes: a fact of it by name (`fact`), whether it holds the fact (`present`), whether the act
//! states it (`stated`), the agent of the act that last asserted it (`agent_of_earlier`), a span of two of its facts (`span`), what it
//! holds in a measure (`holding`), its id (`identity`); or the act's time (`act_time`), the act's agent (`act_agent`), a stated
//! value (`value`), the two bounds of a `between` (`bounds`), or whether another rule holds (`check`).
//!
//! Left out: the operands over a node and its members (a member's, the node's or a peer's fact, a count, a fold), whose declaring is
//! not designed (docs/defects.md row 9a); a stated id or bytes value, which no document gives a written form.

pub mod listing;
mod making;
pub mod operator_word;
pub mod rule_file;
pub mod value_file;

pub use listing::listed;
pub use operator_word::OperatorWord;
pub use rule_file::{OperandFile, RuleFile};
pub use value_file::ValueFile;
