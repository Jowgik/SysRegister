// expect: E0624 associated function `restored` is private
// founder, 2026-11-20: "yes. do it. no weakening": `Starting::restored` takes sides and a kind chosen by its caller; it is `pub(crate)`, so a start outside the
// engine is made by `Starting::of_version` or `Starting::of_mod`, which take the kind version or the mod and give its sides.
pub fn wrong(unit: base::id::Uuid, sides: record::value::Sides, kind: record::start::Under, state: base::id::Uuid) -> engine::command::Starting {
    engine::command::Starting::restored(unit, sides, kind, state)
}
