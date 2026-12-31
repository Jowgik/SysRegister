// expect: compiles
// Beside the wrong programs of this crate: an applied transaction takes moves, a refused one takes a cause.
pub fn applied<C: transaction::outcome::Cause>() -> Result<transaction::Transaction<C>, transaction::refusal::Refusal> {
    transaction::Transaction::applied(&transaction::Trigged::by(loop {}), loop {}, loop {}, loop {}, loop {}, loop {})
}
pub fn refused<C: transaction::outcome::Cause>() -> Result<transaction::Transaction<C>, transaction::refusal::Refusal> {
    transaction::Transaction::refused(&transaction::Trigged::by(loop {}), loop {}, loop {}, loop {}, loop {}, loop {}, loop {})
}
