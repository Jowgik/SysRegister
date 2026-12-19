//! The product's database cap (founder-rulings.md#the-conflicting-pairs-the-audit-named-settled-2026-11-24, 2026-12-02 "yes"): the
//! free tier's 500 MB refuses a write at or over the cap, a free product under it writes, and a paid product (no cap) is never refused.
//! The cap is a number, so these run without a database. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use serve::limit::admit;
use contract::refusal::Refusal;
use hyper::StatusCode;

/// The free tier's database cap in bytes (control::plan::FREE, the one home of the number).
const CAP: u64 = 524_288_000;

#[test]
fn correct_a_free_product_is_refused_at_its_cap_and_allowed_under_it_and_a_paid_product_is_never_refused() -> Result<(), String> {
    if !matches!(admit(Some(CAP), CAP.saturating_sub(1)), Ok(())) {
        return Err(String::from("a free product under its cap was refused"));
    }
    if !matches!(admit(Some(CAP), CAP), Err(Refusal::StorageOverLimit)) {
        return Err(String::from("a free product at its cap was not refused"));
    }
    if !matches!(admit(Some(CAP), CAP.saturating_add(1)), Err(Refusal::StorageOverLimit)) {
        return Err(String::from("a free product over its cap was not refused"));
    }
    if !matches!(admit(None, u64::MAX), Ok(())) {
        return Err(String::from("a paid product, which has no cap, was refused"));
    }
    if Refusal::StorageOverLimit.status() != StatusCode::PAYMENT_REQUIRED {
        return Err(format!("the refusal's status is {:?}, not 402", Refusal::StorageOverLimit.status()));
    }
    if Refusal::StorageOverLimit.code() != "JG1594" {
        return Err(format!("the refusal's code is {}, not JG1594", Refusal::StorageOverLimit.code()));
    }
    Ok(())
}
