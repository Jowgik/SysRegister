// expect: E0603 tuple variant `Text` is private
// A fact value is made only by its constructor, which runs its parser (base::fact::FactValue::text): outside the base crate a
// variant is not built from a raw payload, so no text past its limit, no time before 1970 and no lowest i64 becomes a fact value.
pub fn wrong() -> base::fact::FactValue { base::fact::FactValue::Text(String::new()) }
