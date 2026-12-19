// expect: compiles
// The one way to a Published: a signed head checked against the sealer's key.
pub fn right(head: &seal::head::SignedHead, key: &[u8]) -> Result<seal::publish::Published, seal::refusal::Refusal> { head.published(&seal::head::sealer_key(key)?) }
