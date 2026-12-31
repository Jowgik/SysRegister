//! A fact the record tests state: checked, as every fact is (founder-rulings.md#atoms-and-units, "not checked fails my
//! enforced test."). A statement is made only of a `CheckedFact`, so a test declares its attribute with the widest limits its
//! value's type takes and checks the value against them.

use base::id::Uuid;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use base::fact::{Fact, FactValue};
use support::failure::Failure;

/// The scale a decimal value holds: the second eight bytes of its encoding, after its units.
fn scale_of(value: &FactValue) -> Result<i64, Failure> {
    let bytes = value.encode();
    let part = bytes.get(8..16).ok_or_else(|| Failure::missing("scale after the units of a decimal", &bytes))?;
    let scale = <[u8; 8]>::try_from(part)?;
    Ok(i64::from_be_bytes(scale))
}

/// `value` checked against a declaration of `attribute` as its own type, no narrower than the type.
pub(crate) fn checked(attribute: Uuid, value: &FactValue) -> Result<Fact, Failure> {
    let limits = match value {
        FactValue::Time { .. } => StatedLimits::time(0, i64::MAX),
        FactValue::Amount { .. } => StatedLimits::amount(-i64::MAX, i64::MAX),
        FactValue::YesNo { .. } => StatedLimits::yes_no(0, 1),
        FactValue::Text { .. } => StatedLimits::text(0, 1_048_576, engine::declaration::format::every()),
        FactValue::Bytes { .. } => StatedLimits::bytes(0, 1_048_576),
        FactValue::Number { .. } => StatedLimits::number(i64::MIN, i64::MAX),
        FactValue::Decimal { .. } => StatedLimits::decimal(scale_of(value)?, -i64::MAX, i64::MAX),
    };
    let declaration = FactDeclaration::parse(&attribute.to_string(), &limits)?;
    Ok(Fact::from(declaration.check(value)?))
}
