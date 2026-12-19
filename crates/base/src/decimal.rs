//! A decimal fact (docs/research/decimal-facts.md; founder-rulings.md#atoms-and-units, 2026-11-12, "add number."; design.md
//! principle 5: "The core never computes a business value. The caller states it; the core verifies it."): an exact decimal
//! held as whole units and a scale, the count of digits after the point. 1,450.1234 is 14,501,234 units at scale 4. No float
//! stands anywhere: the units are an i64 and the scale is a closed case of `Scale`, so a value with a scale the engine does
//! not hold cannot be made. The value carries its own scale, so a stored row reads back to the same number with no
//! declaration beside it; that the scale is the one the fact's declaration states is the engine's check (design.md section 6,
//! step 5). The core never adds, multiplies or rounds a decimal: it parses, stores, hashes and compares.

mod decimal_bytes;
pub mod exact;
mod order;
pub mod scale;
mod stated;

pub use exact::Decimal;
pub use scale::Scale;
