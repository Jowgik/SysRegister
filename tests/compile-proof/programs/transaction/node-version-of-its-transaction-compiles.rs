// expect: compiles
// Beside the wrong program: a node version is made by its transaction, whose header gives its time.
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked>(
    header: &node::Header,
    last: &node::Last,
    by: &transaction::Transaction<C>,
) -> Result<node::State<F>, node::refusal::Refusal> {
    let by = by.header();
    node::State::following(header, last, by.wall(), by.id(), by.time(), Vec::new())
}
