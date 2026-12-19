// expect: E0433 cannot find module or crate `store` in this scope
// The unit level stands above the atoms and below the store (founder, 2026-11-17: "yes. crates. that also matches rust."): unit has no dependency on the store, so a program in its closure that names the store is not a program.
pub fn wrong() -> usize {
    let _unreached = store::tag::WallKey::new;
    0
}
