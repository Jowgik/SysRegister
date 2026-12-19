// expect: E0425 cannot find function `of` in module `base::id`
// An attribute is a part of a kind's declaration and no unit (founder-rulings.md#fact-and-unit): nothing converts a unit's id into one.
pub fn wrong() -> base::id::Uuid { base::id::of(loop {}) }
