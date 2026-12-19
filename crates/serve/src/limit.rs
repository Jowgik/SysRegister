//! A product's database cap (founder-rulings.md#the-conflicting-pairs-the-audit-named-settled-2026-11-24, 2026-12-02 "yes": the free
//! tier's 500 MB database). The control plane starts a free product's front with the cap in `SREG_DATABASE_LIMIT`; a paid product's
//! front is started without it, so no cap refuses its writes. The front asks the database's own size (`engine::walls::Walls::measure`,
//! the engine's fifth fixed statement) before a write and refuses it here, its own case and its own HTTP status.

use contract::refusal::Refusal;

/// Why a write in a product's database of `bytes` is refused: `StorageOverLimit`, its own case, when a cap is set and the database is
/// at or over it. `None` is no cap, so a paid product is never refused.
///
/// # Errors
/// `StorageOverLimit` at or over the cap.
pub fn admit(limit: Option<u64>, bytes: u64) -> Result<(), Refusal> {
    match limit {
        Some(cap) if bytes >= cap => Err(Refusal::StorageOverLimit),
        Some(_under) => Ok(()),
        None => Ok(()),
    }
}
