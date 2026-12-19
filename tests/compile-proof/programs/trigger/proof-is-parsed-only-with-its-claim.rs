// expect: E0624 associated function `parse` is private
// A proof is parsed only with the claim it came with (`Claim::received`) or from its stored row: no proof stands apart.
pub fn wrong(key: base::id::Uuid, mac: &[u8]) -> Result<trigger::claim::Proof, trigger::refusal::Refusal> {
    trigger::claim::Proof::parse(key, mac)
}
