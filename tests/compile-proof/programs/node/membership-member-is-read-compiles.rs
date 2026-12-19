// expect: compiles
// Beside the wrong program: a membership change gives its member, read from the column of its atom.
pub fn right(change: &node::change::Change) -> node::member::Member {
    change.member()
}
