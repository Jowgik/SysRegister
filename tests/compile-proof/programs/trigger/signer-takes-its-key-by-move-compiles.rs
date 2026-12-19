// expect: compiles
// Beside the two wrong programs of the key's one owner: the public key is read first, then the signer takes the key.
pub fn right(key: trigger::key::OriginKey) -> Result<(trigger::claim::Signer, trigger::key::PublicKey), trigger::refusal::Refusal> {
    let public = key.public();
    Ok((trigger::claim::Signer::new(key, |_named| loop {}, trigger::claim::Custom::Absent)?, public))
}
