// expect: E0061 takes 6 arguments but 5 arguments were supplied
// A membership kind states its access as an entity kind does (design.md 4.4): the one maker takes it, with no default.
pub fn wrong(state: base::id::Uuid) -> Result<unit::membership::Stating, unit::refusal::Refusal> {
    unit::membership::Membership::stating(state, unit::records::Sensitivity::NotSensitive, &["open"], &["member"], unit::membership::Direction::Flat)
}
