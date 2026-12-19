// expect: E0451 of struct `operators::span::TimeSpan` are private
// A span is made only by `TimeSpan::new`, which refuses an empty or backwards span: its fields are private.
pub fn wrong() -> operators::span::TimeSpan { operators::span::TimeSpan { start: 9, end: 1 } }
