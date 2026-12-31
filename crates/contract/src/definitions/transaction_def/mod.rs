//! The money of the definitions file (ADR 0004; design.md section 5, "A holding is per unit, per measure"; glossary.md, Measure, Holding and
//! Path; founder-rulings.md, "common measures are per wall"): what an account kind and a transaction kind say in the file.
//!
//! - A currency is a measure. An entity kind that holds value writes `"value": {"owe": false, "hold": true, "measures": ["KRW"]}`: the
//!   two sides its units declare at their start (`Sides`, rule 4: whether a unit may go below zero and whether it may go above it) and
//!   the measures it may hold value in. A measure is named as a developer writes a currency, in capitals (`Names::measure`), and the
//!   engine holds its derived id. The kind unit refuses an entity whose measures and sides do not agree (`Unsatisfiable`).
//! - An account is a unit of such a kind. A transfer is one move of one amount in one measure from one unit to another, which balances by
//!   construction (design.md section 5; `JG503` is retired), so no file states a balance and none is checked here.
//! - A transaction kind writes `"effects": ["value", "fact", "membership"]`: what its transactions may do, whole or not at all
//!   (`unit::transactions::Transaction`). Its body is made by the engine's own door of it.
//!
//! Exchange, rounding and revaluation are not ruled (design-gates.md, gate 2) and the file states no rate.

pub mod effect_word;
mod measure_names;
pub mod misplaced;
pub mod transaction_body;
pub mod value_file;
pub mod valuing;

pub use effect_word::EffectWord;
pub(crate) use transaction_body::transaction;
pub use value_file::ValueFile;
pub(crate) use valuing::valued;
