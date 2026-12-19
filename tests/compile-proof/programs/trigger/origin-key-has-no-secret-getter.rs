// expect: E0599 no method named `secret` found
// The secret of an origin's key has no getter: nothing can read it out to write it, print it or log it.
pub fn wrong(key: &trigger::key::OriginKey) -> [u8; 32] {
    key.secret()
}
