// expect: E0624 associated function `of` is private
// Adversarial (2026-11-14): a transaction is made under the proven trigger itself, never under a wall and an id a caller names.
pub fn wrong(wall: base::id::Uuid, trigger: base::id::Uuid) -> transaction::Trigged { transaction::Trigged::of(wall, trigger) }
