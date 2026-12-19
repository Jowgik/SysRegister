// expect: E0451 private
// What a unit is realized under, its kind and the version of it, is made only by `Under::of`, which refuses a name a text column does
// not hold: no unit holds half a kind (design.md 4.7).
pub fn wrong() -> record::start::Under {
    record::start::Under { pinned: loop {}, modding: loop {} }
}
