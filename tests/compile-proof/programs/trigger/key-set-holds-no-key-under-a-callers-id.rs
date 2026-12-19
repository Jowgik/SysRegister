// expect: E0308 mismatched types
// A key set holds each key under the id the key holds (crates/trigger/src/key.rs): a map pairing an id of the caller's
// with a key is no key set, so a proof cannot name one key id and be checked under another key's secret.
pub fn wrong(id: base::id::Uuid, key: trigger::key::HeldKey) -> trigger::key::KeySet {
    std::collections::BTreeMap::from([(id, key)])
}
