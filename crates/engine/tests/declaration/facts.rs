//! The fact declarations' own checks (founder-rulings.md#atoms-and-units, 2026-11-12: "phone=abc accepted fails my corrected
//! test.", "limits must be set to pass my enforced test", "not checked fails my enforced test."): a declaration without the
//! limits of its type does not parse, each fact outside its limits is refused with its exact code beside an in-limit value
//! that passes. That a stored row reads back as the declaration it was is the engine's bar, as the row is made only by the
//! engine (founder-rulings.md#no-sql-and-strict-code). No assert macro (clippy.toml): each check returns `Result<(), String>`.

use engine::declaration::fact::{Class, FactDeclaration, StatedLimits};
use engine::declaration::format::of;
use base::fact::{FactType, FactValue};
use engine::declaration::refusal::{FactRefusal, Refusal};
use base::id;
use base::refusal::Refusal as UnitRefusal;
use base::time;
pub(crate) use fixture::outcome::{shown};
pub(crate) use fixture::shared::NUMBER;
use support::row::want;


const TIME: i64 = 1;
const AMOUNT: i64 = 2;
const YES_NO: i64 = 3;
const BYTES: i64 = 5;

/// The limits of a type that takes a low and a high limit and nothing else, the type read from its number.
fn limits(fact_type: i64, low: i64, high: i64) -> Result<StatedLimits, String> {
    StatedLimits::spanned(FactType::from_number(fact_type).map_err(shown)?, low, high).map_err(shown)
}

/// The format of the classes `classes`.
fn format<const N: usize>(classes: [Class; N]) -> Result<std::collections::BTreeSet<Class>, String> {
    of(classes).map_err(shown)
}

fn declared(stated: &StatedLimits) -> Result<FactDeclaration, String> {
    FactDeclaration::parse(&id::issue().to_string(), stated).map_err(shown)
}

fn passes(declaration: &FactDeclaration, value: FactValue, want: &FactValue) -> Result<(), String> {
    let checked = declaration.check(&value).map_err(shown)?;
    if checked.value() == want && checked.attribute() == declaration.attribute() {
        Ok(())
    } else {
        Err(format!("{value:?} checked as {checked:?}"))
    }
}

fn time(micros: i64) -> Result<i64, String> {
    time::parse(micros).map_err(shown)
}

fn amount(minor: i64) -> Result<i64, String> {
    base::amount::parse_minor(minor).map_err(shown)
}

fn text(value: &str) -> Result<FactValue, String> {
    FactValue::text(base::text::parse(value).map_err(shown)?).map_err(shown)
}

#[test]
fn correct_phone_abc_is_refused_and_a_phone_of_digits_passes() -> Result<(), String> {
    let phone = declared(&StatedLimits::text(10, 14, format([Class::Digit])?))?;
    want("phone=abc", phone.check(&FactValue::text("abc").map_err(shown)?), FactRefusal::FactOutsideFormat)?;
    want("a space where only digits are", phone.check(&FactValue::text("01712 45678").map_err(shown)?), FactRefusal::FactOutsideFormat)?;
    want("a phone of 6 digits", phone.check(&FactValue::text("017123").map_err(shown)?), FactRefusal::FactTooShort)?;
    passes(&phone, FactValue::text("01712345678").map_err(shown)?, &text("01712345678")?)
}

#[test]
fn correct_a_number_out_of_its_range_is_refused_and_one_in_it_passes() -> Result<(), String> {
    let quantity = declared(&limits(NUMBER, 1, 100)?)?;
    want("101 over 100", quantity.check(&FactValue::number(101)), FactRefusal::FactAboveRange)?;
    want("0 under 1", quantity.check(&FactValue::number(0)), FactRefusal::FactBelowRange)?;
    passes(&quantity, FactValue::number(1), &FactValue::number(1))?;
    passes(&quantity, FactValue::number(100), &FactValue::number(100))
}

#[test]
fn correct_a_value_outside_the_allowed_set_is_refused_and_one_in_it_passes() -> Result<(), String> {
    let choices: &[&str] = &["open", "closed"];
    let status = declared(&StatedLimits::text_of(1, 10, format([Class::Letter])?, choices))?;
    want("pending, not open or closed", status.check(&FactValue::text("pending").map_err(shown)?), FactRefusal::FactNotAllowed)?;
    passes(&status, FactValue::text("closed").map_err(shown)?, &text("closed")?)?;
    let consent = declared(&limits(YES_NO, 1, 1)?)?;
    want("no where only yes is allowed", consent.check(&FactValue::yes_no(false)), FactRefusal::FactNotAllowed)?;
    passes(&consent, FactValue::yes_no(true), &FactValue::yes_no(true))?;
    let either = declared(&limits(YES_NO, 0, 1)?)?;
    passes(&either, FactValue::yes_no(false), &FactValue::yes_no(false))
}

#[test]
fn correct_a_too_long_text_is_refused_and_one_in_length_passes() -> Result<(), String> {
    let name = declared(&StatedLimits::text(1, 12, format([Class::Letter, Class::Space])?))?;
    want("19 characters over 12", name.check(&FactValue::text("Sayed Nadim Hossain").map_err(shown)?), FactRefusal::FactTooLong)?;
    want("an empty name", name.check(&FactValue::text("").map_err(shown)?), FactRefusal::FactTooShort)?;
    want("a hasanta that follows no letter", name.check(&FactValue::text("\u{9cd}ক").map_err(shown)?), FactRefusal::FactOutsideFormat)?;
    want("a symbol after a letter", name.check(&FactValue::text("a€").map_err(shown)?), FactRefusal::FactOutsideFormat)?;
    want("a digit after a letter", name.check(&FactValue::text("a1").map_err(shown)?), FactRefusal::FactOutsideFormat)?;
    passes(&name, FactValue::text("মুক্তা").map_err(shown)?, &text("মুক্তা")?)?;
    passes(&name, FactValue::text("সৈয়দ নাদিম").map_err(shown)?, &text("সৈয়দ নাদিম")?)
}

/// Audit S15: a declared length counts characters and the store's cap counts bytes, two checks with two causes. A Bengali
/// letter is 3 bytes, so a name whose characters fit a declaration of up to `text::LIMIT` characters can pass the store's
/// `text::LIMIT` bytes: the declaration lets it through and the store refuses it with its own code (JG302).
#[test]
fn correct_a_text_whose_characters_fit_its_declaration_but_whose_bytes_pass_the_store_cap_is_refused_with_jg302() -> Result<(), String> {
    let most = i64::try_from(base::text::LIMIT).map_err(shown)?;
    let longest = declared(&StatedLimits::text(1, most, format([Class::Letter])?))?;
    let fits = "ক".repeat(base::text::LIMIT / 3);
    passes(&longest, FactValue::text(fits.clone()).map_err(shown)?, &text(&fits)?)?;
    // Decided 2026-11-13f, "no fact without parser": the text over the store's cap is refused where the value is made, by
    // its parser, so it never reaches the declaration's check.
    let over = "ক".repeat((base::text::LIMIT / 3).saturating_add(1));
    match FactValue::text(over) {
        Err(base::refusal::Refusal::TextTooLong) => Ok(()),
        other => Err(format!("349526 characters within the declared length, 1048578 bytes over the store's cap: want TextTooLong (JG302) where the value is made, got {other:?}")),
    }
}

#[test]
fn correct_a_time_an_amount_and_bytes_are_held_to_their_limits() -> Result<(), String> {
    let due = declared(&limits(TIME, 1_000, 2_000)?)?;
    want("a time before the earliest", due.check(&FactValue::time(time(999)?).map_err(shown)?), FactRefusal::FactBelowRange)?;
    want("a time after the latest", due.check(&FactValue::time(time(2_001)?).map_err(shown)?), FactRefusal::FactAboveRange)?;
    passes(&due, FactValue::time(time(1_500)?).map_err(shown)?, &FactValue::time(time(1_500)?).map_err(shown)?)?;
    let price = declared(&limits(AMOUNT, 0, 1_000_000)?)?;
    want("a price below zero", price.check(&FactValue::amount(amount(-1)?).map_err(shown)?), FactRefusal::FactBelowRange)?;
    passes(&price, FactValue::amount(amount(2_500)?).map_err(shown)?, &FactValue::amount(amount(2_500)?).map_err(shown)?)?;
    let scan = declared(&limits(BYTES, 1, 4)?)?;
    want("5 bytes over 4", scan.check(&FactValue::bytes(vec![1, 2, 3, 4, 5]).map_err(shown)?), FactRefusal::FactTooLong)?;
    want("no bytes", scan.check(&FactValue::bytes(vec![]).map_err(shown)?), FactRefusal::FactTooShort)?;
    passes(&scan, FactValue::bytes(vec![1, 2]).map_err(shown)?, &FactValue::bytes(base::blob::parse(&[1, 2]).map_err(shown)?).map_err(shown)?)
}

#[test]
fn correct_a_value_of_another_type_is_refused_with_jg060() -> Result<(), String> {
    let quantity = declared(&limits(NUMBER, 1, 100)?)?;
    want("text where a number is declared", quantity.check(&FactValue::text("5").map_err(shown)?), FactRefusal::Declaration(Refusal::ValueTypeMismatch))?;
    let consent = declared(&limits(YES_NO, 0, 1)?)?;
    want("a number where a yes/no is declared", consent.check(&FactValue::number(1)), FactRefusal::Declaration(Refusal::ValueTypeMismatch))
}

#[test]
fn enforced_a_declaration_without_the_limits_of_its_type_does_not_parse() -> Result<(), String> {
    let attribute = id::issue().to_string();
    let parse = |stated: &StatedLimits| FactDeclaration::parse(&attribute, stated);
    want("text with no format", StatedLimits::spanned(FactType::Text, 1, 10), FactRefusal::LimitsMissing)?;
    want("text with a format of no class", of(std::iter::empty::<Class>()), FactRefusal::LimitsMissing)?;
    let none: &[&str] = &[];
    want("an empty allowed set", parse(&StatedLimits::text_of(1, 10, format([Class::Letter])?, none)), FactRefusal::LimitsMissing)?;
    want("type 0", FactType::from_number(0), base::refusal::Refusal::FactTypeUnknown)?;
    // Fact types are 1 to 7 (Decimal is 7): the first number above them is no type, as 0 below them is.
    want("type 8", FactType::from_number(8), base::refusal::Refusal::FactTypeUnknown)?;
    want("a number from 10 to 1", parse(&limits(NUMBER, 10, 1)?), FactRefusal::LimitsReversed)?;
    want("a yes/no of 2", parse(&limits(YES_NO, 0, 2)?), FactRefusal::LimitOutOfType)?;
    want("a length below 0", parse(&limits(BYTES, -1, 4)?), FactRefusal::LimitOutOfType)?;
    want("a length over 1 MiB", parse(&limits(BYTES, 0, 1_048_577)?), FactRefusal::LimitOutOfType)?;
    want("a time before 1970", parse(&limits(TIME, -1, 4)?), FactRefusal::LimitOutOfType)?;
    want("the lowest amount", parse(&limits(AMOUNT, i64::MIN, 4)?), FactRefusal::LimitOutOfType)?;
    want("a format bit no class has", Class::from_number(512), FactRefusal::LimitOutOfType)?;
    let outside: &[&str] = &["open", "closed2"];
    want("an allowed value outside the format", parse(&StatedLimits::text_of(1, 10, format([Class::Letter])?, outside)), FactRefusal::ChoiceOutsideLimits)?;
    let twice: &[&str] = &["open", "open"];
    want("an allowed value stated twice", parse(&StatedLimits::text_of(1, 10, format([Class::Letter])?, twice)), FactRefusal::ChoiceRepeated)?;
    want("an attribute that is no id", FactDeclaration::parse("not an id", &limits(NUMBER, 1, 10)?), FactRefusal::Declaration(Refusal::Unit(UnitRefusal::IdMalformed)))
}

#[test]
fn correct_the_fact_refusals_have_the_codes_jg073_to_jg084() -> Result<(), String> {
    let codes = [
        (FactRefusal::LimitsMissing, "JG073"),
        (FactRefusal::LimitsReversed, "JG074"),
        (FactRefusal::LimitOutOfType, "JG075"),
        (FactRefusal::LimitNotOfType, "JG076"),
        (FactRefusal::ChoiceOutsideLimits, "JG077"),
        (FactRefusal::ChoiceRepeated, "JG078"),
        (FactRefusal::FactOutsideFormat, "JG079"),
        (FactRefusal::FactTooShort, "JG080"),
        (FactRefusal::FactTooLong, "JG081"),
        (FactRefusal::FactBelowRange, "JG082"),
        (FactRefusal::FactAboveRange, "JG083"),
        (FactRefusal::FactNotAllowed, "JG084"),
        (FactRefusal::Declaration(Refusal::ValueTypeMismatch), "JG060"),
    ];
    match codes.iter().find(|(refusal, code)| refusal.code() != *code) {
        None => Ok(()),
        Some((refusal, code)) => Err(format!("{refusal:?} shows {}, not {code}", refusal.code())),
    }
}

#[test]
fn correct_a_value_encodes_and_decodes_by_its_type_once_for_every_holder_of_a_fact() -> Result<(), String> {
    let values = [
        FactValue::time(time(1_500)?).map_err(shown)?,
        FactValue::amount(amount(-2_500)?).map_err(shown)?,
        FactValue::yes_no(true),
        FactValue::text(base::text::parse("মুক্তা").map_err(shown)?).map_err(shown)?,
        FactValue::bytes(base::blob::parse(&[1, 2, 3]).map_err(shown)?).map_err(shown)?,
        FactValue::number(-7),
    ];
    for value in values {
        let read = FactValue::decode(value.fact_type(), &value.encode()).map_err(shown)?;
        if read != value {
            return Err(format!("{value:?} read back as {read:?}"));
        }
    }
    if FactValue::number(1).encode() != 1_i64.to_be_bytes() {
        return Err(String::from("a number is not its 8 big-endian bytes"));
    }
    want("a number of 3 bytes", FactValue::decode(FactType::Number, &[1, 2, 3]).map_err(FactRefusal::from), FactRefusal::Declaration(Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength)))?;
    want("a yes/no of byte 2", FactValue::decode(FactType::YesNo, &[2]).map_err(FactRefusal::from), FactRefusal::Declaration(Refusal::Unit(base::refusal::Refusal::ValueFlagInvalid)))
}
