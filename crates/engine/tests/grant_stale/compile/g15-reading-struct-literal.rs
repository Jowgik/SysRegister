// expect: E0451 fields `wall`, `unit` and `version` of struct `engine::command::Reading` are private
// A Reading has private fields, so no one names a wall, a unit and a version by hand.
pub fn made(wall: base::id::Uuid, unit: base::id::Uuid) -> engine::command::Reading {
    engine::command::Reading { wall, unit, version: 7 }
}
