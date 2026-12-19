// expect: compiles
// Beside the wrong programs: a wall is opened on the database's clock, which a caller names and gives no time.
pub fn right() -> engine::writer::Clock {
    engine::writer::Clock::System
}
