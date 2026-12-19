// expect: compiles
// Beside operator-value-built-without-its-parser.rs: the constructor, which refuses a time before 1970.
pub fn right(at: i64) -> Result<operators::value::Value, base::refusal::Refusal> { base::fact::FactValue::time(at).map(operators::value::Value::fact) }
