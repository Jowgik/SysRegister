// expect: E0061 this function takes 7 arguments but 8 arguments were supplied
// A refused transaction moves nothing: the constructor takes a cause and no moves, so a refusal with paths cannot be made.
pub fn wrong<C: transaction::outcome::Cause>() {
    let _made = transaction::Transaction::<C>::refused(&transaction::Trigged::by(loop {}), loop {}, loop {}, loop {}, loop {}, loop {}, loop {}, loop {});
}
