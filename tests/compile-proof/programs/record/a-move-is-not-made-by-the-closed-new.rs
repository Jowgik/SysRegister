// expect: E0624 associated function `new` is private
// founder, 2026-11-20: "yes. do it. no weakening": `Move::new` is `pub(crate)` to the record crate; the engine makes a leg by `Declared::moving`
// (`Move::declared`) and reads one back by `Move::stored`, each a named door of the owner.
pub fn wrong(measure: base::id::Uuid, from: base::id::Uuid, to: base::id::Uuid) -> Result<record::path::Move, record::refusal::Refusal> {
    record::path::Move::new(measure, 1, from, to)
}
