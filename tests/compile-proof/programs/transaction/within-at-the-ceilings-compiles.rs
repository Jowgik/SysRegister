// expect: compiles
// An act's counts at each ceiling are held (crates/transaction/src/ceiling.rs, `Within::of`, Decided 2026-11-15d, 1); the
// generated program of `Within` holds that nothing else makes one.
pub fn right() -> Result<transaction::ceiling::Within, transaction::refusal::Refusal> {
    transaction::ceiling::Within::of(
        transaction::ceiling::PATHS,
        transaction::ceiling::FACTS,
        transaction::ceiling::MEMBERSHIPS,
        transaction::ceiling::STARTS,
    )
}
