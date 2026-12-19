// expect: compiles
// Beside operator-span-built-without-its-parser.rs: the constructor.
pub fn right(start: i64, end: i64) -> Result<operators::span::TimeSpan, operators::refusal::Refusal> { operators::span::TimeSpan::new(start, end) }
