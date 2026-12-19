// expect: compiles
// Beside the wrong programs of this crate that name the engine and sea_query: the atom crate record names base, the one crate every atom stands on.
pub fn right(id: base::id::Uuid) -> base::id::Uuid {
    id
}
