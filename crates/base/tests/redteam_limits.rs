//! Red team (ADR 0004; plan.md step 4; docs/design/core-rules.md bar 5). The values drawn from outside, each held to the byte
//! limit and the range its one parser states: text and bytes at exactly the limit and one past it, the amount at the least i64 and
//! one below it, a text column holding a NUL and one that does not, and a fact value built at the limit and past it. A refusal is
//! named by its own code, never by the word "refused", and each refusal stands beside the good case beside it.

use base::amount;
use base::blob;
use base::fact::FactValue;
use base::refusal::Refusal;
use base::text;

/// A string of `bytes` bytes, every one an ASCII `a`, so its length and its byte count are the same.
fn of_bytes(bytes: usize) -> Result<String, String> {
    String::from_utf8(vec![b'a'; bytes]).map_err(|why| format!("a string of {bytes} bytes could not be made: {why}"))
}

#[test]
fn redteam_text_at_the_byte_limit_is_taken_and_one_past_it_is_text_too_long() -> Result<(), String> {
    let at = of_bytes(text::LIMIT)?;
    if text::parse(&at) != Ok(at.clone()) {
        return Err(format!("a text of {} bytes, the limit, was refused", text::LIMIT));
    }
    let past = text::LIMIT.checked_add(1).ok_or_else(|| String::from("the limit is the most usize"))?;
    let over = of_bytes(past)?;
    match text::parse(&over) {
        Err(Refusal::TextTooLong) => {}
        other => return Err(format!("a text of {past} bytes, one past the limit, gave {other:?}, not TextTooLong")),
    }
    Ok(())
}

#[test]
fn redteam_bytes_at_the_byte_limit_are_taken_and_one_past_it_is_blob_too_long() -> Result<(), String> {
    let at = vec![7_u8; blob::LIMIT];
    if blob::parse(&at) != Ok(at.clone()) {
        return Err(format!("bytes of {} bytes, the limit, were refused", blob::LIMIT));
    }
    let past = blob::LIMIT.checked_add(1).ok_or_else(|| String::from("the limit is the most usize"))?;
    match blob::parse(&vec![7_u8; past]) {
        Err(Refusal::BlobTooLong) => {}
        other => return Err(format!("bytes of {past} bytes, one past the limit, gave {other:?}, not BlobTooLong")),
    }
    Ok(())
}

#[test]
fn redteam_an_amount_at_the_least_i64_is_taken_and_one_below_it_is_out_of_range() -> Result<(), String> {
    if amount::parse_minor(amount::LEAST) != Ok(amount::LEAST) {
        return Err(format!("the least amount {} was refused", amount::LEAST));
    }
    match amount::parse_minor(i64::MIN) {
        Err(Refusal::AmountOutOfRange) => {}
        other => return Err(format!("the lowest i64 gave {other:?}, not AmountOutOfRange")),
    }
    Ok(())
}

#[test]
fn redteam_a_text_column_holding_a_nul_is_refused_and_one_without_it_is_taken() -> Result<(), String> {
    match text::column("a\0b") {
        Err(Refusal::TextHoldsNul) => {}
        other => return Err(format!("a text column holding a NUL gave {other:?}, not TextHoldsNul")),
    }
    if text::column("ab") != Ok("ab") {
        return Err(String::from("a text column holding no NUL was refused"));
    }
    Ok(())
}

#[test]
fn redteam_a_fact_value_past_the_byte_limit_is_refused_and_one_at_it_is_taken() -> Result<(), String> {
    let at = of_bytes(text::LIMIT)?;
    match FactValue::text(at.as_str()) {
        Ok(_) => {}
        Err(refused) => return Err(format!("a fact text of {} bytes, the limit, was refused: {refused:?}", text::LIMIT)),
    }
    let past = text::LIMIT.checked_add(1).ok_or_else(|| String::from("the limit is the most usize"))?;
    let over = of_bytes(past)?;
    if FactValue::text(over.as_str()).is_ok() {
        return Err(format!("a fact text of {past} bytes, one past the limit, was taken"));
    }
    if FactValue::amount(i64::MIN).is_ok() {
        return Err(String::from("a fact amount of the lowest i64, no amount, was taken"));
    }
    Ok(())
}
