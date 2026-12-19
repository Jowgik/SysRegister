// expect: E0599 no variant, associated function, or constant named `Hand` found for enum `engine::writer::Clock` in the current scope
// Decided 2026-11-15c (founder-rulings.md#identity-agent-permission, "on a timer of one minute when no batch comes"): outside
// the engine's own tests no writer has a timer struck by hand, so a production writer's attempt counts are written each minute
// (crates/engine/Cargo.toml, the hand-clock feature only its dev-dependency turns on). Its control: system-clock-compiles.rs.
pub fn wrong() -> engine::writer::Clock {
    engine::writer::Clock::Hand
}
