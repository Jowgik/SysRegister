// expect: E0599 no variant, associated function, or constant named `tag` found for enum `Member` in the current scope
// design.md section 3: a membership row names its member in the reference column of the member's atom; there is no text tag
// of the atom to read or give.
pub fn wrong(member: node::member::Member) -> &'static str {
    node::member::Member::tag(&member)
}
