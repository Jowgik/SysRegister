// expect: compiles
// Beside the wrong program of this crate: a key set, made only by its parser, proves a claim at a time.
pub fn right(received: trigger::claim::Received, keys: &trigger::key::KeySet) -> usize {
    let _proven = received.verify(keys, loop {}, base::fact::Facts::None);
    0
}
