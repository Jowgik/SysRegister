// expect: compiles
// Beside the one above: the same stating, judged by `declared`, is a `Membership` or a refusal.
pub fn right(state: base::id::Uuid) -> Result<unit::membership::Membership, unit::refusal::Refusal> {
    unit::membership::Membership::stating(state, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a"], unit::membership::Direction::Flat)?
        .rule("open", "a", unit::membership::Count::at_least(1), unit::membership::Count::at_most(0))?
        .declared()
}
