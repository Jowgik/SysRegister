//! The value of an operand: a fact's value (`base::fact::FactValue`, its one home, each variant made by its own parser), an id,
//! or a span. Time, amount and number are three types of one i64, so a rule that sets a time beside an amount is refused when
//! it is declared.

pub mod operand_value;
mod value_bytes;
pub mod value_type;

pub use operand_value::{Value, ValueCase};
pub use value_type::ValueType;
