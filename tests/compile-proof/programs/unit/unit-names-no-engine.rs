// expect: E0433 cannot find module or crate `engine` in this scope
// The unit level stands below the engine (founder, 2026-11-17: "yes. crates. that also matches rust."): unit has no dependency on the engine, so a program in its closure that names the engine is not a program.
pub fn wrong() -> usize {
    let _unreached = engine::cause::Cause::code;
    0
}
