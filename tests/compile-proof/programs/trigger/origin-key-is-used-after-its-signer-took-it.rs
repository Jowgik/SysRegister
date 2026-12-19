// expect: E0382 borrow of moved value
// A signer takes the origin's key by move: once it holds the key, the key has no other owner to use it.
pub fn wrong(key: trigger::key::OriginKey) -> Result<(trigger::claim::Signer, trigger::key::PublicKey), trigger::refusal::Refusal> {
    let signer = trigger::claim::Signer::new(key, |_named| loop {}, trigger::claim::Custom::Absent)?;
    Ok((signer, key.public()))
}
