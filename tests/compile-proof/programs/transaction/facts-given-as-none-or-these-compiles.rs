// expect: compiles
// Beside the wrong program of this crate: facts are none by their own case, or these, a first and the rest.
pub fn right<C: transaction::outcome::Cause>(first: base::fact::Fact) -> usize {
    let _none = transaction::Transaction::<C>::refused(&transaction::Trigged::by(loop {}), loop {}, loop {}, loop {}, loop {}, loop {}, base::fact::Facts::None);
    let _these = transaction::Transaction::<C>::refused(&transaction::Trigged::by(loop {}), loop {}, loop {}, loop {}, loop {}, loop {}, base::fact::Facts::None.with(first));
    0
}
