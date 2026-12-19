// expect: compiles
// Beside sealer-is-never-cloned.rs: a sealer is made from its seed and moves whole to its one owner.
pub fn right() -> sealer::signing::Sealer {
    sealer::signing::Sealer::for_wall(base::id::issue(), [0_u8; 32])
}
