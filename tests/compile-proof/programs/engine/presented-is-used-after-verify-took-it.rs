// expect: E0382 use of moved value
// Move semantics (docs/design/rust-properties.md): `Presented::verify` takes the command's trigger by move, so the writer
// proves it once and holds no copy to prove again.
pub fn wrong(
    presented: engine::command::Presented,
    keys: &trigger::key::KeySet,
    facts: engine::declaration::fact::CheckedFacts,
    again: engine::declaration::fact::CheckedFacts,
) -> bool {
    let first = presented.verify(keys, 1, facts);
    let second = presented.verify(keys, 1, again);
    first.is_ok() && second.is_ok()
}
