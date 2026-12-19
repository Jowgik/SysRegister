// expect: compiles
// Beside the wrong programs of this crate: a move names its ends by the unit's own id, the only id type the crate offers. `Move::new` is `pub(crate)`; `Move::declared` is the door outside the crate.
pub fn right() -> Result<record::path::Move, record::refusal::Refusal> {
    record::path::Move::declared(loop {}, loop {}, loop {}, loop {})
}
