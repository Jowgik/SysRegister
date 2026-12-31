//! The kinds a wall holds, as the kinds route shows them (ADR 0005 section 5; design.md 4.7): each kind version in force, its class, name,
//! version, the transaction that carried it and its body, each part of the body read from the parsed kind through its class's own
//! accessors, never from its bytes and never from SQL. A rule is shown as the text of its two operands and its operator, each word of
//! which is written once here; every match over an engine enum names every case.

mod answers;
mod expansion_shown;
mod facts_shown;
mod kind_shown;
mod limits_shown;
pub mod named_kinds;
pub mod naming;
mod node_shown;
mod operand_text;
mod record_shown;
mod rules_shown;
mod value_shown;
mod words;

pub use answers::{CountAnswer, EffectAnswer, ExpansionAnswer, KindAnswer, KindEndAnswer, KindFactAnswer, KindNamedAnswer, KindVersionAnswer, KindVersionsAnswer, KindsAnswer, LimitsAnswer, NodeAnswer, OperationAnswer, PairAnswer, ParameterAnswer, RecordAnswer, RuleAnswer, TransactionAnswer, TransitionAnswer, ValueAnswer};
pub use named_kinds::{named_kinds, named_shown};
pub use naming::Naming;
