// expect: E0451 of struct `Version` are private
// A kind version is declared by an act and numbered by the shelf of its wall (founder, 2026-11-17: "bulid the kinds first."): `Version` has no public field, so no version of a kind is built outside `Shelf::declared` and `Version::stored`, and no caller chooses a version number.
pub fn wrong<B>(pinned: unit::Pinned, body: B) -> unit::shelf::Version<B> {
    unit::shelf::Version { pinned, body }
}
