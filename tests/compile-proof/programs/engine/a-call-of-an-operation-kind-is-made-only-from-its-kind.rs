// expect: E0451 fields `grant` and `steps` of struct `engine::grant::Calling` are private
// design.md 4.1 and 4.5: an act that calls an operation kind needs the kind's one grant and is the kind's expansion; the call is made
// only from the declared kind (`Calling::of`), so no caller pairs a grant with steps the kind does not have.
pub fn wrong(grant: action::operation::Operation) -> engine::grant::Calling {
    engine::grant::Calling { grant, steps: std::collections::BTreeSet::new() }
}
