// expect: E0599 no variant, associated function, or constant named `Relation` found for enum `Opens` in the current scope
// What a change opens with is a closed set of two, a fact and a holding: no third case can be named.
pub fn wrong() -> record::state::Opens { record::state::Opens::Relation }
