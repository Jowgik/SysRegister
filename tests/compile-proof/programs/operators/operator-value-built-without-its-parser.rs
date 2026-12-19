// expect: E0603 tuple variant `Time` is private
// A value is made only by its constructor, which runs its parser: no time before 1970 is set into a rule as a raw payload.
pub fn wrong() -> operators::value::Value { operators::value::Value::fact(base::fact::FactValue::Time(-1)) }
