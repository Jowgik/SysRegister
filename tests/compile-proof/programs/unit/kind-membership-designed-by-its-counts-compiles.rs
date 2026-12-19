// expect: compiles
// Beside kind-membership-without-its-counts.rs: a membership kind is made by its counts, which the maker judges, and a pair rule is added by the one method that sets it.
pub fn right() -> Result<unit::membership::Membership, unit::refusal::Refusal> {
    unit::membership::Membership::stating(loop {}, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], unit::membership::Direction::Flat)?
        .rule("open", "member", unit::membership::Count::between(3, 3)?, unit::membership::Count::between(3, 3)?)?
        .declared()
        .map(unit::membership::Membership::pairs_once)
}
