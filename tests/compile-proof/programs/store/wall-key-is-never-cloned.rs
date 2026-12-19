// expect: E0277 Clone` is not satisfied
// A wall's key has one owner: it is not `Clone`, so no second hold of its secret can be made from it.
pub fn wrong(key: &store::tag::WallKey) -> store::tag::WallKey {
    <store::tag::WallKey as Clone>::clone(key)
}
