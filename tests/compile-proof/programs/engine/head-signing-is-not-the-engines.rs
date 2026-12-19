// expect: E0433 cannot find module or crate `sealer` in this scope
// The signing key is held by the separate sealer (design.md E5), in a crate the engine does not depend on: in the engine's closure the
// sealer is no crate at all, so the engine has no item that holds a key or signs a head.
pub fn wrong() {
    drop(sealer::signing::Sealer::for_wall(base::id::issue(), [0_u8; 32]));
}
