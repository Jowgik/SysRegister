// expect: E0308 mismatched types
// Option D (founder-rulings.md#atoms-and-units: "A unit holds its id and time as private properties set once by the
// engine"): a replayed clock takes the outcomes the engine answered on an earlier record; a caller's number for a time is
// not a program.
pub fn wrong() -> engine::writer::Clock {
    engine::writer::Clock::Replay(vec![5_i64])
}
