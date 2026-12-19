// expect: E0308 mismatched types
// Adversarial (2026-11-14): a fact row read back is no row its trigger lends: raw parts never become the row the store writes.
pub fn wrong(wall: base::id::Uuid, trigger: base::id::Uuid, fact: base::fact::Fact) -> trigger::fact::Row<'static> {
    trigger::fact::Row::stored(wall, trigger, fact)
}
