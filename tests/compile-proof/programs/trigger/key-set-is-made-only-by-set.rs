// expect: E0599 no associated function or constant named `new` found for struct `KeySet` in the current scope
// Adversarial (2026-11-14): a key set is made only by `set`, which refuses one id given twice: no caller drops a key silently.
pub fn wrong(first: trigger::key::HeldKey, second: trigger::key::HeldKey) -> trigger::key::KeySet {
    let mut keys = trigger::key::KeySet::new();
    let _first = keys.insert(first);
    let _second = keys.insert(second);
    keys
}
