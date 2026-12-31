//! A fact value as a literal of the dump.

use base::fact::FactValue;
use base::refusal::Refusal as UnitRefusal;
use contract::refusal::Refusal;
use sea_query::{Expr, Value};

/// A text value of the dump.
pub(super) fn text(value: &str) -> Expr {
    Expr::val(Value::String(Some(String::from(value))))
}

/// The literal of one fact value, by its type.
pub(super) fn literal(value: &FactValue) -> Result<Expr, Refusal> {
    Ok(match value {
        FactValue::Time { 0: at, .. } => Expr::val(Value::BigInt(Some(*at))),
        FactValue::Amount { 0: minor, .. } => Expr::val(Value::BigInt(Some(*minor))),
        FactValue::Number { 0: number, .. } => Expr::val(Value::BigInt(Some(*number))),
        FactValue::YesNo { 0: flag, .. } => Expr::val(Value::Bool(Some(*flag))),
        FactValue::Text { 0: held, .. } => text(held),
        FactValue::Bytes { 0: held, .. } => Expr::val(Value::Bytes(Some(held.clone()))),
        FactValue::Decimal { 0: held, .. } => text(&decimal_text(held)?),
    })
}

/// A decimal written as Postgres reads a numeric literal: its sign, its whole digits, and its scale's digits after a point.
///
/// # Errors
/// `StatementMismatch` for a scale that does not fit the platform's size.
fn decimal_text(decimal: &base::decimal::Decimal) -> Result<String, Refusal> {
    let scale = usize::try_from(decimal.scale().digits()).map_err(|_beyond| UnitRefusal::StatementMismatch)?;
    let digits = decimal.units().unsigned_abs().to_string();
    let wanted = scale.checked_add(1).ok_or(UnitRefusal::StatementMismatch)?;
    let mut padded = String::with_capacity(wanted);
    for _zero in digits.len()..wanted {
        padded.push('0');
    }
    padded.push_str(&digits);
    let point = padded.len().checked_sub(scale).ok_or(UnitRefusal::StatementMismatch)?;
    let mut shown = String::with_capacity(padded.len().checked_add(2).ok_or(UnitRefusal::StatementMismatch)?);
    if decimal.units() < 0 {
        shown.push('-');
    }
    for (at, digit) in padded.chars().enumerate() {
        if at == point && scale > 0 {
            shown.push('.');
        }
        shown.push(digit);
    }
    Ok(shown)
}
