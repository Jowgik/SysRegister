// expect: compiles
// Beside trigger-origin-matched-without-its-case.rs: every origin is named, and no arm holds a unit id or an agent id.
pub fn right(origin: &unit::triggers::Origin) -> i64 {
    match origin {
        unit::triggers::Origin::Signed => 1,
        unit::triggers::Origin::Scheduled { .. } => 2,
        unit::triggers::Origin::Reacting { .. } => 3,
    }
}
