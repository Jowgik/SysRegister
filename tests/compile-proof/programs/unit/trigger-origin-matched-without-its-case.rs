// expect: E0004 non-exhaustive patterns: `&Origin::Reacting { .. }` not covered
// The origin of a trigger kind is a closed choice, signed or caused (design.md section 4): a match over it that leaves a case out is not a program, so an origin added to the crates is a build error wherever origins are matched.
pub fn wrong(origin: &unit::triggers::Origin) -> i64 {
    match origin {
        unit::triggers::Origin::Signed => 1,
        unit::triggers::Origin::Scheduled { .. } => 2,
    }
}
