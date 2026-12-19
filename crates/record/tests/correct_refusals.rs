//! The record's refusals: one variant and one code per cause (JG3xx), and a refusal of the abstract unit passes up whole,
//! keeping its own code.

mod common;

use base::blob;
use record::refusal::Refusal;
use base::text;
use common::{fine, want};
use base::id;
use base::refusal::Refusal as UnitRefusal;

#[test]
fn correct_a_refusal_of_the_unit_passes_up_with_its_own_code() -> Result<(), String> {
    let passed = Refusal::from(UnitRefusal::IdNotVersion7);
    if passed != Refusal::Unit(UnitRefusal::IdNotVersion7) || passed.code() != UnitRefusal::IdNotVersion7.code() {
        return Err(format!("the unit's refusal passed up as {passed:?} with code {}", passed.code()));
    }
    want("an id that is not version 7, read by the record", base::id::parse("not an id").map(|_m| ()), UnitRefusal::IdMalformed)?;
    let issued = id::issue();
    base::id::parse(&issued.to_string()).map(|_m| ()).map_err(|refusal| format!("an issued id refused: {refusal:?}"))
}

#[test]
fn correct_a_text_or_bytes_value_over_its_limit_is_refused_and_one_at_the_limit_is_kept() -> Result<(), String> {
    let at_limit = "a".repeat(text::LIMIT);
    let kept = text::parse(&at_limit).map_err(|refusal| format!("a text at the limit refused: {refusal:?}"))?;
    if kept.as_str() != at_limit {
        return Err(String::from("a text changed in the parser"));
    }
    want("a text over the limit", text::parse(&"a".repeat(text::LIMIT.saturating_add(1))).map_err(Refusal::from), Refusal::Unit(UnitRefusal::TextTooLong))?;
    let blob_at_limit = vec![0_u8; blob::LIMIT];
    let _kept_bytes = fine("bytes at the limit", blob::parse(&blob_at_limit))?;
    want("bytes over the limit", blob::parse(&vec![0_u8; blob::LIMIT.saturating_add(1)]).map_err(Refusal::from), Refusal::Unit(UnitRefusal::BlobTooLong))
}
