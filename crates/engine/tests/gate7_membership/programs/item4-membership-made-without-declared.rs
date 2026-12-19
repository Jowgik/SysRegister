// expect: E0308 mismatched types
// Item 4: a kind that has had its rules given but not been judged by `declared` is a `Stating`, not a `Membership`: JG1214 cannot be skipped.
pub fn wrong(state: base::id::Uuid) -> Result<unit::membership::Membership, unit::refusal::Refusal> {
    unit::membership::Membership::stating(state, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a"], unit::membership::Direction::Flat)?
        .rule("open", "a", unit::membership::Count::at_least(1), unit::membership::Count::at_most(0))
}
