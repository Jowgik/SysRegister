//! The decimal fact's own checks (docs/research/decimal-facts.md): exact parsing with no float, the scale a case of its own, the
//! stored form reading back to the same value, and the order of two values at two scales. No assert macro (clippy.toml): each
//! check returns `Result<(), Failure>`.

use base::decimal::Decimal;
use support::failure::Failure;
use support::row::want;
use base::fact::{FactType, FactValue};
use base::refusal::Refusal;
use std::cmp::Ordering;

fn same(got: Ordering, want: Ordering, what: &'static str) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, &want, &got)) }
}

#[test]
fn correct_text_is_read_exactly_and_its_scale_is_its_digits_after_the_point() -> Result<(), Failure> {
    let rate = Decimal::from_text("0.0825")?;
    if rate.units() != 825 || rate.scale().digits() != 4 {
        return Err(Failure::unequal("the units and scale of 0.0825", &(825, 4), &rate));
    }
    let eight = Decimal::from_text("-1450.12345678")?;
    if eight.units() != -145_012_345_678 || eight.scale().digits() != 8 {
        return Err(Failure::unequal("the units and scale of -1450.12345678", &(-145_012_345_678_i64, 8), &eight));
    }
    let whole = Decimal::from_text("12")?;
    if whole.units() != 12 || whole.scale().digits() != 0 {
        return Err(Failure::unequal("the units and scale of 12", &(12, 0), &whole));
    }
    let yardik = Decimal::from_text("9999999999.99999999")?;
    if yardik.units() != 999_999_999_999_999_999 {
        return Err(Failure::unequal("the units of the numeric(18,8) maximum", &999_999_999_999_999_999_i64, &yardik));
    }
    want("two points", Decimal::from_text("1.5.2"), &Refusal::DecimalMalformed)?;
    want("no digit before the point", Decimal::from_text(".5"), &Refusal::DecimalMalformed)?;
    want("no digit after the point", Decimal::from_text("5."), &Refusal::DecimalMalformed)?;
    want("an exponent", Decimal::from_text("1e3"), &Refusal::DecimalMalformed)?;
    want("a leading plus", Decimal::from_text("+1"), &Refusal::DecimalMalformed)?;
    want("empty", Decimal::from_text(""), &Refusal::DecimalMalformed)?;
    want("19 digits after the point", Decimal::from_text("0.1234567890123456789"), &Refusal::DecimalScaleTooLarge)?;
    want("one past i64", Decimal::from_text("9223372036854775808"), &Refusal::DecimalOutOfRange)?;
    want("the lowest i64", Decimal::parse(i64::MIN, 2), &Refusal::DecimalOutOfRange)?;
    want("scale 19", Decimal::parse(1, 19), &Refusal::DecimalScaleTooLarge)?;
    want("scale -1", Decimal::parse(1, -1), &Refusal::DecimalScaleTooLarge)
}

#[test]
fn deterministic_a_stored_decimal_reads_back_to_the_same_value_and_bytes() -> Result<(), Failure> {
    for (units, scale) in [(0, 0), (825, 4), (-145_012_345_678, 8), (i64::MAX, 18), (-i64::MAX, 0)] {
        let made = FactValue::decimal(units, scale)?;
        let back = FactValue::decode(&FactType::Decimal, &made.encode())?;
        if back != made || back.encode() != made.encode() || made.encode().len() != 16 {
            return Err(Failure::unequal("a stored decimal read back, of 16 bytes", &(&made, made.encode()), &(&back, back.encode())));
        }
    }
    want("15 bytes", FactValue::decode(&FactType::Decimal, &[0_u8; 15]), &Refusal::ValueBytesWrongLength)?;
    let mut bad_scale = 5_i64.to_be_bytes().to_vec();
    bad_scale.extend_from_slice(&19_i64.to_be_bytes());
    want("a stored scale of 19", FactValue::decode(&FactType::Decimal, &bad_scale), &Refusal::DecimalScaleTooLarge)?;
    let mut lowest = i64::MIN.to_be_bytes().to_vec();
    lowest.extend_from_slice(&0_i64.to_be_bytes());
    want("a stored lowest i64", FactValue::decode(&FactType::Decimal, &lowest), &Refusal::DecimalOutOfRange)
}

#[test]
fn correct_two_values_at_two_scales_are_ordered_as_numbers_and_at_one_scale_by_their_units() -> Result<(), Failure> {
    let at = |text: &str| Decimal::from_text(text);
    same(at("1.50")?.compare(&at("1.5")?), Ordering::Equal, "1.50 against 1.5")?;
    same(at("1.5")?.compare(&at("1.50")?), Ordering::Equal, "1.5 against 1.50")?;
    same(at("1.5")?.compare(&at("1.501")?), Ordering::Less, "1.5 against 1.501")?;
    same(at("1.501")?.compare(&at("1.5")?), Ordering::Greater, "1.501 against 1.5")?;
    same(at("-1.5")?.compare(&at("-1.501")?), Ordering::Greater, "-1.5 against -1.501")?;
    same(at("-1.501")?.compare(&at("-1.5")?), Ordering::Less, "-1.501 against -1.5")?;
    same(at("-0.001")?.compare(&at("0")?), Ordering::Less, "-0.001 against 0")?;
    same(at("0.0825")?.compare(&at("0.0826")?), Ordering::Less, "0.0825 against 0.0826")?;
    same(at("0.000000000000000001")?.compare(&at("1")?), Ordering::Less, "1e-18 against 1")?;
    same(at("999999999.999999999")?.compare(&at("1000000000")?), Ordering::Less, "just under a billion")
}

#[test]
fn immutable_a_value_of_one_number_at_two_scales_is_two_facts_and_the_encoding_tells_them_apart() -> Result<(), Failure> {
    let (a, b) = (FactValue::decimal_text("1.50")?, FactValue::decimal_text("1.5")?);
    if a == b || a.encode() == b.encode() {
        return Err(Failure::unequal("1.50 and 1.5, the scale covered by the leaf", "two values", &(a, b)));
    }
    Ok(())
}
