//! The rules of a kind in the definitions file (ADR 0004; founder-rulings.md#atoms-and-units, 2026-12-01, "do it"; founder,
//! 2026-11-17: "we define set of generic operations allowed. the kinds and values will be only compared."): an entity, an agent or a
//! membership kind writes `"rules": [{"left": <operand>, "operator": <word>, "right": <operand>}]`. Each rule is made by the operators
//! crate's one door, `Rule::declared`, from its closed set of operators and operands, and handed to the kind's own door
//! (`Stateful::ruled`, or `Stating::ruled` for a membership kind), so a rule written in the file is held to the checks the same rule made
//! in Rust is held to, and the engine judges it at every start and change of a unit of the kind, and at every join, leave, state move
//! and fact change of a node (ADR 0020). The file adds no operator, no operand and no check of its own.
//!
//! An operand reads the unit the act changes: a fact of it by name (`fact`), whether it holds the fact (`present`), whether the act
//! states it (`stated`), the agent of the act that last asserted it (`agent_of_earlier`), a span of two of its facts (`span`), what it
//! holds in a measure (`holding`), its id (`identity`); or the act's time (`act_time`), the act's agent (`act_agent`), a stated
//! value (`value`), the two bounds of a `between` (`bounds`), or whether another rule holds (`check`).
//!
//! A membership kind's rule is over its node (ADR 0020): a fact of the node by name (`node_fact`), and the count of the members a filter
//! takes (`count`), the filter naming a member kind and a member state, or any of each. The kind's own door refuses a rule of a node that
//! reads a unit's fact, and a rule of a unit that reads a node's fact or a count.
//!
//! Left out: a member's or a peer's fact and a fold over the members, which ADR 0020 does not decide; a stated id or bytes value, which
//! no document gives a written form.

pub mod filter_file;
pub mod fold_file;
pub mod listing;
mod making;
pub mod operator_word;
pub mod rule_file;
pub mod value_file;

pub use filter_file::{FilterFile, KindWord, StateWord};
pub use fold_file::{FoldFile, FoldWord};
pub use listing::listed;
pub use operator_word::OperatorWord;
pub use rule_file::{OperandFile, RuleFile};
pub use value_file::ValueFile;
