//! The record's refusals: one variant and one code per cause (`JG3xx`), and a refusal of the abstract unit passes up whole,
//! keeping its own code.

mod common;

use base::blob;
use record::refusal::Refusal;
use base::text;
use common::{fine, want};
use base::id;
use base::refusal::Refusal as UnitRefusal;
use support::failure::Failure;

#[test]
fn correct_a_refusal_of_the_unit_passes_up_with_its_own_code() -> Result<(), Failure> {
    let passed = Refusal::from(UnitRefusal::IdNotVersion7);
    if passed != Refusal::Unit(UnitRefusal::IdNotVersion7) || passed.code() != UnitRefusal::IdNotVersion7.code() {
        return Err(Failure::unequal("the unit's refusal passed up, with its code", &(UnitRefusal::IdNotVersion7, UnitRefusal::IdNotVersion7.code()), &(&passed, passed.code())));
    }
    want("an id that is not version 7, read by the record", id::parse("not an id").map(|_m| ()), &UnitRefusal::IdMalformed)?;
    let issued = id::issue();
    Ok(id::parse(&issued.to_string()).map(|_m| ())?)
}

#[test]
fn correct_a_text_or_bytes_value_over_its_limit_is_refused_and_one_at_the_limit_is_kept() -> Result<(), Failure> {
    let at_limit = "a".repeat(text::LIMIT);
    let kept = text::parse(&at_limit)?;
    if kept.as_str() != at_limit {
        return Err(Failure::unequal("a text at the limit, parsed", &at_limit, &kept));
    }
    let over_text = text::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("one past the text limit"))?;
    want("a text over the limit", text::parse(&"a".repeat(over_text)).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::TextTooLong))?;
    let blob_at_limit = vec![0_u8; blob::LIMIT];
    let _kept_bytes = fine("bytes at the limit", blob::parse(&blob_at_limit))?;
    let over_blob = blob::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("one past the bytes limit"))?;
    want("bytes over the limit", blob::parse(&vec![0_u8; over_blob]).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::BlobTooLong))
}
