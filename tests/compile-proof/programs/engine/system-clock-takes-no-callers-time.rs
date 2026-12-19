// expect: E0618 expected function
// Decided 2026-11-13d (founder-rulings.md#the-test, "db time."): the writer's time is the database's, read inside the
// transaction it commits; the clock a caller opens a wall with carries no time of the caller's.
pub fn wrong() -> engine::writer::Clock {
    engine::writer::Clock::System(5_i64)
}
