// expect: compiles
// Beside the wrong program: the one list of white space, at the crate root.
pub fn right(text: &str) -> bool {
    base::blank::is_blank(text)
}
