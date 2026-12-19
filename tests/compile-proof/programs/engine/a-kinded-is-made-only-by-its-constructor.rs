// expect: E0451 fields `pinned` and `modding` of struct `Under` are private
// The kind of a start is made only by `record::start::Under::of` or `Under::modded`, which refuse a name a text column does not hold
// and a version below 1: no start names half a kind. The kind is a property of the unit held once in its start row, never two facts it
// states; its fields are not public, so neither a name, a version nor a mod can be set around the makers.
pub fn wrong() -> record::start::Under {
    record::start::Under { pinned: loop {}, modding: record::start::Modding::Unmodded }
}
