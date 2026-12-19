// expect: compiles
// Beside the wrong programs of this crate that name the engine and sea_query: base names itself, and a program that uses it compiles.
pub fn right(text: &str) -> bool {
    base::blank::is_blank(text)
}
