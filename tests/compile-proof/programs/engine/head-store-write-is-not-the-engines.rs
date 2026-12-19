// expect: E0433 cannot find module or crate `sealer` in this scope
// The head store's write (design.md E5, design-gates.md gate 1: the seal's head is held where the engine cannot write) is the sealer crate's
// `sealer::store::HeadStore`, and the engine crate does not depend on that crate: in the engine's closure the sealer is no crate at all, so
// no item of the engine writes a signed head.
pub fn wrong() {
    sealer::store::HeadStore::write(loop {}, loop {});
}
