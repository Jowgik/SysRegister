//! A fact the record tests state: checked, as every fact is (founder-rulings.md#atoms-and-units, "not checked fails my
//! enforced test."). A statement is made only of a `CheckedFact`, so a test declares its attribute with the widest limits its
//! value's type takes and checks the value against them.

use base::id::Uuid;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use base::fact::{Fact, FactValue};

/// The scale a decimal value holds: the second eight bytes of its encoding, after its units.
fn scale_of(value: &FactValue) -> Result<i64, String> {
    let bytes = value.encode();
    let part = bytes.get(8..16).ok_or_else(|| String::from("a decimal encodes its units and its scale"))?;
    let scale = <[u8; 8]>::try_from(part).map_err(|failure| format!("{failure:?}"))?;
    Ok(i64::from_be_bytes(scale))
}

/// `value` checked against a declaration of `attribute` as its own type, no narrower than the type.
pub(crate) fn checked(attribute: Uuid, value: &FactValue) -> Result<Fact, String> {
    let limits = match value {
        FactValue::Time { .. } => StatedLimits::time(0, i64::MAX),
        FactValue::Amount { .. } => StatedLimits::amount(-i64::MAX, i64::MAX),
        FactValue::YesNo { .. } => StatedLimits::yes_no(0, 1),
        FactValue::Text { .. } => StatedLimits::text(0, 1_048_576, engine::declaration::format::every()),
        FactValue::Bytes { .. } => StatedLimits::bytes(0, 1_048_576),
        FactValue::Number { .. } => StatedLimits::number(i64::MIN, i64::MAX),
        FactValue::Decimal { .. } => StatedLimits::decimal(scale_of(value)?, -i64::MAX, i64::MAX),
    };
    let declaration = FactDeclaration::parse(&attribute.to_string(), &limits).map_err(|refusal| format!("a declaration refused: {refusal:?}"))?;
    declaration.check(value).map(Fact::from).map_err(|refusal| format!("a fact refused: {refusal:?}"))
}
