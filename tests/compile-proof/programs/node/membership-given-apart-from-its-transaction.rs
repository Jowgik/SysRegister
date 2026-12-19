// expect: E0624 associated function `parse` is private
// design.md E7: a membership is not given apart from the roster: `Changes::parse`, private to the node crate, takes the drafts
// the roster numbered, whose fields only the roster writes (the generated program of `Numbered` holds them, E0451), and an act
// takes the request's memberships only as `Linked`, which `Asked::admit` makes.
pub fn wrong() -> Result<node::change::Changes, node::refusal::Refusal> {
    node::change::Changes::parse(
        loop {},
        loop {},
        vec![node::change::Numbered { member: loop {}, node: loop {}, step: loop {}, sequence: 1, place: 1, count_after: 1 }],
    )
}
