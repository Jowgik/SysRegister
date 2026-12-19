// expect: compiles
// The list of white space is a property of text at the crate root, owned by no atom (audit O9): blank text is read by `base::blank`.
pub fn right(text: &str) -> bool {
    base::blank::is_blank(text)
}
