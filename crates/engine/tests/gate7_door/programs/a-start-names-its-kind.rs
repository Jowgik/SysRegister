// expect: E0624 associated function `restored` is private
// A start read back from a stored command is restored by the engine's own door, which no caller may call.
pub fn restored(unit: base::id::Uuid, sides: record::value::Sides, kind: record::start::Under, state: base::id::Uuid) -> engine::command::Starting {
    engine::command::Starting::restored(unit, sides, kind, state)
}
