// expect: compiles
// Beside kind-membership-without-its-rules.rs: a node membership kind is stated by its states, given a rule per pair of states, and declared only when each pair has its rule.
pub fn right() -> Result<unit::membership::Membership, unit::refusal::Refusal> {
    unit::membership::Membership::stating(loop {}, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["item"], unit::membership::Direction::Flat)?
        .rule("open", "item", unit::membership::Count::at_most(3), unit::membership::Count::any())?
        .declared()
        .map(|kind| kind.pairs_once().no_duplicate_nodes())
}
