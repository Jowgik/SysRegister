// expect: compiles
// Ban 17: the units a path leaves and reaches are named by the unit's own `base::id::Uuid`; no id type wraps them.
pub fn right(path: &record::path::Path) -> (base::id::Uuid, base::id::Uuid) {
    (path.from(), path.to())
}
