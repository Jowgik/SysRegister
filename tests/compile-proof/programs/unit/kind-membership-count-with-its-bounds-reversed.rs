// expect: E0451 of struct `Count` are private
// A count rule is at least, at most, between or any, made only by its constructors: `Count` has no public field, so no count has its lower bound above its upper one but by `Count::between`, which refuses it (JG1240).
pub fn wrong() -> unit::membership::Count {
    unit::membership::Count { low: 5, high: unit::membership::Top::AtMost(1) }
}
