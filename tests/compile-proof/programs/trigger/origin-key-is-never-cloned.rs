// expect: E0277 Clone` is not satisfied
// An origin's private key has one owner: it is not `Clone`, so no second hold of its secret can be made from it.
pub fn wrong(key: &trigger::key::OriginKey) -> trigger::key::OriginKey {
    <trigger::key::OriginKey as Clone>::clone(key)
}
