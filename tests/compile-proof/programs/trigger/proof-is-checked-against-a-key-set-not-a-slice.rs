// expect: E0308 mismatched types
// A claim is proven against a `KeySet`, whose parser refuses one key id held twice: a plain slice of keys, which could hold
// the id the proof names twice, is not accepted.
pub fn wrong(received: trigger::claim::Received, keys: &[trigger::key::OriginKey]) -> usize {
    let _proven = received.verify(keys, loop {}, base::fact::Facts::None);
    0
}
