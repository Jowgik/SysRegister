// expect: E0433 cannot find module or crate `engine` in this scope
// An atom crate stands below the engine and names none of it (design.md section 4, ADR 0004): transaction has no dependency on the engine, so a program in its closure that names the engine is not a program.
pub fn wrong() -> usize {
    let _ = engine::cause::Cause::code;
    0
}
