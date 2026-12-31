//! Red team (ADR 0004; plan.md step 4; docs/design/core-rules.md bar 5). The values drawn from outside, each held to the byte
//! limit and the range its one parser states: text and bytes at exactly the limit and one past it, the amount at the least i64 and
//! one below it, a text column holding a NUL and one that does not, and a fact value built at the limit and past it. A refusal is
//! named by its own code, never by the word "refused", and each refusal stands beside the good case beside it.

use base::amount;
use base::blob;
use base::fact::FactValue;
use base::refusal::Refusal;
use base::text;
use support::failure::Failure;

/// A string of `bytes` bytes, every one an ASCII `a`, so its length and its byte count are the same.
fn of_bytes(bytes: usize) -> String {
    "a".repeat(bytes)
}

#[test]
fn redteam_text_at_the_byte_limit_is_taken_and_one_past_it_is_text_too_long() -> Result<(), Failure> {
    let at = of_bytes(text::LIMIT);
    let taken = text::parse(&at);
    if taken != Ok(at.clone()) {
        return Err(Failure::unequal("a text at the limit", &Ok::<_, Refusal>(at), &taken));
    }
    let past = text::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("one past the text limit"))?;
    let over = of_bytes(past);
    match text::parse(&over) {
        Err(Refusal::TextTooLong) => {}
        other => return Err(Failure::unrefused(&Refusal::TextTooLong, &other)),
    }
    Ok(())
}

#[test]
fn redteam_bytes_at_the_byte_limit_are_taken_and_one_past_it_is_blob_too_long() -> Result<(), Failure> {
    let at = vec![7_u8; blob::LIMIT];
    let taken = blob::parse(&at);
    if taken != Ok(at.clone()) {
        return Err(Failure::unequal("bytes at the limit", &Ok::<_, Refusal>(at), &taken));
    }
    let past = blob::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("one past the bytes limit"))?;
    match blob::parse(&vec![7_u8; past]) {
        Err(Refusal::BlobTooLong) => {}
        other => return Err(Failure::unrefused(&Refusal::BlobTooLong, &other)),
    }
    Ok(())
}

#[test]
fn redteam_an_amount_at_the_least_i64_is_taken_and_one_below_it_is_out_of_range() -> Result<(), Failure> {
    let least = amount::parse_minor(amount::LEAST);
    if least != Ok(amount::LEAST) {
        return Err(Failure::unequal("the least amount", &Ok::<_, Refusal>(amount::LEAST), &least));
    }
    match amount::parse_minor(i64::MIN) {
        Err(Refusal::AmountOutOfRange) => {}
        other => return Err(Failure::unrefused(&Refusal::AmountOutOfRange, &other)),
    }
    Ok(())
}

#[test]
fn redteam_a_text_column_holding_a_nul_is_refused_and_one_without_it_is_taken() -> Result<(), Failure> {
    match text::column("a\0b") {
        Err(Refusal::TextHoldsNul) => {}
        other => return Err(Failure::unrefused(&Refusal::TextHoldsNul, &other)),
    }
    let taken = text::column("ab");
    if taken != Ok("ab") {
        return Err(Failure::unequal("a text column holding no NUL", &Ok::<_, Refusal>("ab"), &taken));
    }
    Ok(())
}

#[test]
fn redteam_a_fact_value_past_the_byte_limit_is_refused_and_one_at_it_is_taken() -> Result<(), Failure> {
    let at = of_bytes(text::LIMIT);
    match FactValue::text(at.as_str()) {
        Ok(_) => {}
        Err(refused) => return Err(Failure::from(refused).within("a fact text at the limit")),
    }
    let past = text::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("one past the text limit"))?;
    let over = of_bytes(past);
    let long = FactValue::text(over.as_str());
    if long != Err(Refusal::TextTooLong) {
        return Err(Failure::unrefused(&Refusal::TextTooLong, &long));
    }
    let lowest = FactValue::amount(i64::MIN);
    if lowest != Err(Refusal::AmountOutOfRange) {
        return Err(Failure::unrefused(&Refusal::AmountOutOfRange, &lowest));
    }
    Ok(())
}
