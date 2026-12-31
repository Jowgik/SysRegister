//! Adversarial (2026-11-14): attacks on the properties every atom stands on. Each test passes while its property holds.

use base::blank;
use support::failure::Failure;
use support::row::want;
use base::fact::{FactType, FactValue};
use base::id;
use base::leaf::{Domain, Field};
use base::refusal::Refusal;
use base::time::{self, Last};
use base::{CodeMalformed, amount, blob, code_number, text};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn a_derived_id_keeps_its_time_past_48_bits_of_milliseconds() -> Result<(), Failure> {
    let seed = [7_u8; 32];
    // 2^48 ms after 1970, in microseconds (year 10889): the first time a 48-bit field cannot hold.
    let past_field = time::parse(281_474_976_710_656_000)?;
    let last_in_field = 281_474_976_710_655_000_i64;
    let epoch = id::derive(seed, 0)?;
    let before = id::derive(seed, last_in_field)?;
    // The id's time field carries the time it was given, at the field's edges.
    if id::micros(epoch) != Ok(0) {
        return Err(Failure::unequal("the time the id at 1970 carries", &0, &id::micros(epoch)));
    }
    if id::micros(before) != Ok(last_in_field) {
        return Err(Failure::unequal("the time the id at the last time of the field carries", &last_in_field, &id::micros(before)));
    }
    match id::derive(seed, past_field) {
        Err(refused) if refused == Refusal::ClockBeyondRange => {
            if refused.code() != "JG203" {
                return Err(Failure::unequal("the code of a time past the 48-bit field", "JG203", refused.code()));
            }
            Ok(())
        }
        Err(refused) => Err(Failure::unrefused(&Refusal::ClockBeyondRange, &refused).within("a time past the 48-bit field")),
        Ok(after) => match id::micros(after) {
            Ok(time) if time == past_field => Ok(()),
            got => Err(Failure::unequal("the time the id past the 48-bit field carries", &past_field, &got)),
        },
    }
}

#[test]
fn no_two_codes_share_a_number_and_a_malformed_code_is_refused() -> Result<(), Failure> {
    for (one, other) in [("JG56", "JG056"), ("JG0", "JG00"), ("JG300", "JG0300"), ("JG1", "JG000000000000000001")] {
        if let (Ok(first), Ok(second)) = (code_number(one), code_number(other))
            && first == second
        {
            return Err(Failure::standing("two codes that share a number", &[(one, first), (other, second)]));
        }
    }
    let malformed = [
        "", "JG", "jg1", "XJG1", "JG-1", "JG+1", "JG 1", "JG1 ", "JG1a", "JG\u{0661}", "JG99999999999999999999",
        "JG1000000000000000000",
    ];
    for code in malformed {
        match code_number(code) {
            Err(CodeMalformed::NotTheForm | CodeMalformed::NotADigit) => {}
            Ok(number) => return Err(Failure::standing("a malformed code read as a number", &[(code, number)])),
        }
    }
    Ok(())
}

#[test]
fn a_wall_admits_no_time_before_1970() -> Result<(), Failure> {
    for (what, got) in [("a wall's first time", Last::Never.admit(-1)), ("a time after a last one before 1970", Last::was(-10).and_then(|last| last.admit(-5)))] {
        match got {
            Err(Refusal::TimeBeforeEpoch) => {
                if Refusal::TimeBeforeEpoch.code() != "JG205" {
                    return Err(Failure::unequal("TimeBeforeEpoch's code", "JG205", Refusal::TimeBeforeEpoch.code()).within(what));
                }
            }
            Err(refused) => return Err(Failure::unrefused(&Refusal::TimeBeforeEpoch, &refused).within(what)),
            Ok(admitted) => return Err(Failure::unrefused(&Refusal::TimeBeforeEpoch, &admitted).within(what)),
        }
    }
    Ok(())
}

#[test]
fn the_white_space_list_is_unicode_white_space() -> Result<(), Failure> {
    for c in '\0'..=char::MAX {
        if blank::is_white_space(c) != c.is_whitespace() {
            return Err(Failure::unequal("a character that is white space by one list alone", &c.is_whitespace(), &blank::is_white_space(c)).within(&c));
        }
    }
    Ok(())
}

#[test]
fn text_of_only_invisible_characters_is_blank() -> Result<(), Failure> {
    for invisible in ["\u{200B}", "\u{2060}", "\u{FEFF}", "\u{00AD}", "\u{180E}", "\u{200B}\u{200C}\u{200D}"] {
        if !blank::is_blank(invisible) {
            return Err(Failure::standing("a text that shows nothing and is not blank", &[invisible]));
        }
    }
    Ok(())
}

#[test]
fn every_base_refusal_has_its_own_code_and_number() -> Result<(), Failure> {
    let mut codes = BTreeSet::new();
    let mut numbers = BTreeSet::new();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/refusal.rs");
    let read = |code: &str| {
        let number = code_number(code).map_err(|malformed| Failure::unequal("a code", "a well-formed code", &malformed))?;
        Ok(Refusal::from_number(number)?)
    };
    for refusal in ban::table(&source, "Refusal", read, Refusal::code)? {
        let code = refusal.code();
        let parsed = code_number(code);
        if parsed != Ok(refusal.number()) {
            return Err(Failure::unequal("the number the refusal's code reads as", &refusal.number(), &parsed).within(&refusal));
        }
        if !codes.insert(code) {
            return Err(Failure::standing("a code given twice", &[code]));
        }
        if !numbers.insert(refusal.number()) {
            return Err(Failure::standing("a number given twice", &[refusal.number()]));
        }
    }
    Ok(())
}

#[test]
fn every_fact_value_round_trips_at_its_edges_and_every_bad_stored_form_is_refused() -> Result<(), Failure> {
    let longest = "a".repeat(text::LIMIT);
    let values = [
        FactValue::time(0),
        FactValue::time(i64::MAX),
        FactValue::amount(0),
        FactValue::amount(i64::MAX),
        FactValue::amount(-9_223_372_036_854_775_807),
        Ok(FactValue::yes_no(false)),
        Ok(FactValue::yes_no(true)),
        FactValue::text(""),
        FactValue::text("\0\u{1}\u{1b}\u{7f}\u{85}\u{feff}\u{10ffff}"),
        FactValue::text(longest.as_str()),
        FactValue::bytes(b"".as_slice()),
        FactValue::bytes([0xFF_u8, 0x00, 0xC3]),
        FactValue::bytes(vec![0_u8; blob::LIMIT]),
        Ok(FactValue::number(i64::MIN)),
        Ok(FactValue::number(-1)),
        Ok(FactValue::number(i64::MAX)),
        FactValue::decimal(-i64::MAX, 18),
        FactValue::decimal(0, 0),
    ];
    for stated in values {
        let value = stated?;
        let kind = value.fact_type();
        let bytes = value.encode();
        let typed = FactType::from_number(kind.number()).map_err(|r| Failure::from(r).within(&kind))?;
        let back = FactValue::decode(&typed,&bytes).map_err(|r| Failure::from(r).within(&kind))?;
        if back != value {
            return Err(Failure::unequal("a value read back", &value, &back));
        }
        if back.encode() != bytes {
            return Err(Failure::unequal("a value encoded twice", &bytes, &back.encode()));
        }
    }
    let over = text::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("one past the text limit"))?;
    let refused = [
        ("a time of 7 bytes", FactType::Time, vec![0_u8; 7], Refusal::ValueBytesWrongLength),
        ("a time of 9 bytes", FactType::Time, vec![0_u8; 9], Refusal::ValueBytesWrongLength),
        ("a time before 1970", FactType::Time, (-1_i64).to_be_bytes().to_vec(), Refusal::TimeBeforeEpoch),
        ("the lowest amount", FactType::Amount, i64::MIN.to_be_bytes().to_vec(), Refusal::AmountOutOfRange),
        ("a flag of 2", FactType::YesNo, vec![2_u8], Refusal::ValueFlagInvalid),
        ("a flag of 255", FactType::YesNo, vec![255_u8], Refusal::ValueFlagInvalid),
        ("an empty flag", FactType::YesNo, Vec::new(), Refusal::ValueBytesWrongLength),
        ("a flag of 2 bytes", FactType::YesNo, vec![1_u8, 0], Refusal::ValueBytesWrongLength),
        ("a cut UTF-8 sequence", FactType::Text, vec![0xC3_u8], Refusal::ValueNotUtf8),
        ("a surrogate", FactType::Text, vec![0xED_u8, 0xA0, 0x80], Refusal::ValueNotUtf8),
        ("an overlong NUL", FactType::Text, vec![0xC0_u8, 0x80], Refusal::ValueNotUtf8),
        ("text past the limit", FactType::Text, vec![b'a'; over], Refusal::TextTooLong),
        ("bytes past the limit", FactType::Bytes, vec![0_u8; over], Refusal::BlobTooLong),
        ("a number of no bytes", FactType::Number, Vec::new(), Refusal::ValueBytesWrongLength),
    ];
    for (what, fact_type, bytes, refusal) in refused {
        want(what, FactValue::decode(&fact_type,&bytes).map(|value| value.fact_type()), &refusal)?;
    }
    for number in [0, 8, -1, i64::MIN, i64::MAX] {
        want(&format!("fact type {number}"), FactType::from_number(number), &Refusal::FactTypeUnknown)?;
    }
    want("the lowest amount stated", FactValue::amount(i64::MIN), &Refusal::AmountOutOfRange)?;
    want("a time before 1970 stated", FactValue::time(-1), &Refusal::TimeBeforeEpoch)?;
    for minor in [i64::MAX, -9_223_372_036_854_775_807, 0] {
        let kept = amount::parse_minor(minor).map_err(|r| Failure::from(r).within(&minor))?;
        if kept.checked_neg().is_none() {
            return Err(Failure::missing("negation", &kept));
        }
    }
    Ok(())
}

#[test]
fn no_two_field_lists_share_a_leaf_in_any_domain() -> Result<(), Failure> {
    let unit = id::issue();
    let one = Field::count(1)?;
    let lists: Vec<(&str, Vec<Field<'static>>)> = vec![
        ("no field", Vec::new()),
        ("absent", vec![Field::Absent]),
        ("absent twice", vec![Field::Absent, Field::Absent]),
        ("empty text", vec![Field::Text(Cow::Borrowed(""))]),
        ("empty bytes", vec![Field::Bytes(Cow::Borrowed(b"".as_slice()))]),
        ("text ab", vec![Field::Text(Cow::Borrowed("ab"))]),
        ("bytes ab", vec![Field::Bytes(Cow::Borrowed(b"ab".as_slice()))]),
        ("text a, text b", vec![Field::Text(Cow::Borrowed("a")), Field::Text(Cow::Borrowed("b"))]),
        ("text a NUL b", vec![Field::Text(Cow::Borrowed("a\0b"))]),
        ("text a, empty, b", vec![Field::Text(Cow::Borrowed("a")), Field::Text(Cow::Borrowed("")), Field::Text(Cow::Borrowed("b"))]),
        ("time 5", vec![Field::Time(5)]),
        ("int 5", vec![Field::Int(5)]),
        ("int 0", vec![Field::Int(0)]),
        ("flag no", vec![Field::Flag(false)]),
        ("flag yes", vec![Field::Flag(true)]),
        ("a leaf of zeros", vec![Field::Leaf([0_u8; 32])]),
        ("32 zero bytes", vec![Field::Bytes(Cow::Owned(vec![0_u8; 32]))]),
        ("an id", vec![Field::Id(unit)]),
        ("the id's bytes", vec![Field::Bytes(Cow::Owned(unit.as_bytes().to_vec()))]),
        ("a count of 1, int 2", vec![one.clone(), Field::Int(2)]),
        ("int 2, a count of 1", vec![Field::Int(2), one]),
        ("bytes holding a text field's encoding", vec![Field::Bytes(Cow::Owned(vec![6_u8, 0, 0, 0, 1, b'a']))]),
    ];
    let domains = [
        Domain::Record, Domain::Trigger, Domain::Action, Domain::Transaction, Domain::TreeLeaf, Domain::TreeNode, Domain::Block,
        Domain::Row, Domain::Command, Domain::Node,
    ];
    let mut seen: BTreeMap<[u8; 32], String> = BTreeMap::new();
    for domain in domains {
        for (what, fields) in &lists {
            let made = domain.leaf(fields).map_err(|r| Failure::from(r).within(&(&domain, what)))?;
            let named = format!("{domain:?} {what}");
            if let Some(before) = seen.insert(made, named.clone()) {
                return Err(Failure::standing("two field lists of one leaf", &[before, named]));
            }
        }
    }
    let pairs = [
        (Field::Text(Cow::Borrowed("ab")), Field::Text(Cow::Owned(String::from("ab")))),
        (Field::Bytes(Cow::Borrowed(b"ab".as_slice())), Field::Bytes(Cow::Owned(b"ab".to_vec()))),
    ];
    for (lent, owned) in pairs {
        let from_lent = Domain::Record.leaf(&[lent])?;
        let from_owned = Domain::Record.leaf(&[owned])?;
        if from_lent != from_owned {
            return Err(Failure::unequal("the leaf of a lent and of an owned field of the same bytes", &from_lent, &from_owned));
        }
    }
    Ok(())
}
