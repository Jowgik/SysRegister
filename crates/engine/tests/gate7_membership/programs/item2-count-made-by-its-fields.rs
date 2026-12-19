// expect: E0451 fields `low` and `high` of struct `Count` are private
// Item 2: a count has no public field, so no count holds a lower bound above its upper one but by `Count::between`, which refuses it.
pub fn wrong() -> unit::membership::Count {
    unit::membership::Count { low: loop {}, high: loop {} }
}
