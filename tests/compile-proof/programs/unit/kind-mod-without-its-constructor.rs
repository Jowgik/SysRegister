// expect: E0451 of struct `Mod` are private
// A unit's mod is data made only by `Mod::of`, from the kind version it modifies: `Mod` has no public field, so no mod names a kind it was not made from.
pub fn wrong(kind: unit::Pinned, body: unit::transactions::Transaction) -> unit::mods::Mod<unit::transactions::Transaction> {
    unit::mods::Mod { kind, body }
}
