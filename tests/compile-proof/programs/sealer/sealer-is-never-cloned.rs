// expect: E0277 Clone` is not satisfied
// The sealer's signing key has one owner, the sealer: it is not `Clone`, so no second hold of the key can be made from it.
pub fn wrong(sealer: &sealer::signing::Sealer) -> sealer::signing::Sealer {
    <sealer::signing::Sealer as Clone>::clone(sealer)
}
