// expect: E0624 associated function `stored` is private
// founder, 2026-11-20: "yes. do it. no weakening": `Version::stored` is `pub(crate)` to the unit crate; a version is read back by `Stored::of`, which
// takes the class number and gives the version of the class it names, or by `Shelf::restored_from`.
pub fn wrong(name: &str, body: &str) -> Result<unit::shelf::Version<unit::agent::Agent>, unit::refusal::Refusal> {
    unit::shelf::Version::<unit::agent::Agent>::stored(5, name, 1, body)
}
