//! The product's database cap (founder-rulings.md#the-conflicting-pairs-the-audit-named-settled-2026-11-24, 2026-12-02 "yes"): the
//! free tier's 500 MB refuses a write at or over the cap, a free product under it writes, and a paid product (no cap) is never refused.
//! The cap is a number, so these run without a database. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use serve::limit::admit;
use contract::refusal::Refusal;
use hyper::StatusCode;
use support::failure::Failure;

/// The free tier's database cap in bytes (`control::plan::FREE`, the one home of the number).
const CAP: u64 = 524_288_000;

#[test]
fn correct_a_free_product_is_refused_at_its_cap_and_allowed_under_it_and_a_paid_product_is_never_refused() -> Result<(), Failure> {
    let under = admit(Some(CAP), CAP.checked_sub(1).ok_or_else(|| Failure::overflow("one byte under the cap"))?);
    if !matches!(under, Ok(())) {
        return Err(Failure::unequal("a free product under its cap", &Ok::<(), Refusal>(()), &under));
    }
    let at = admit(Some(CAP), CAP);
    if !matches!(at, Err(Refusal::StorageOverLimit)) {
        return Err(Failure::unequal("a free product at its cap", &Refusal::StorageOverLimit, &at));
    }
    let over = admit(Some(CAP), CAP.checked_add(1).ok_or_else(|| Failure::overflow("one byte over the cap"))?);
    if !matches!(over, Err(Refusal::StorageOverLimit)) {
        return Err(Failure::unequal("a free product over its cap", &Refusal::StorageOverLimit, &over));
    }
    let paid = admit(None, u64::MAX);
    if !matches!(paid, Ok(())) {
        return Err(Failure::unequal("a paid product, which has no cap", &Ok::<(), Refusal>(()), &paid));
    }
    if Refusal::StorageOverLimit.status() != StatusCode::PAYMENT_REQUIRED {
        return Err(Failure::unequal("the refusal's status", &StatusCode::PAYMENT_REQUIRED, &Refusal::StorageOverLimit.status()));
    }
    if Refusal::StorageOverLimit.code() != "JG1594" {
        return Err(Failure::unequal("the refusal's code", "JG1594", Refusal::StorageOverLimit.code()));
    }
    Ok(())
}
