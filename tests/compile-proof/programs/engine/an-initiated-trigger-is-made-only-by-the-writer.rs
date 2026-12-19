// expect: E0624 associated function `of` is private
// A trigger that a kind caused carries no key and is started by the wall's own writer: `Initiated` has no maker outside the
// engine, so no caller starts an act as a kind, and the one case of `Origination` that holds it cannot be built from outside.
pub fn wrong(wall: base::id::Uuid, agent: base::id::Uuid, caused: trigger::source::Caused) -> engine::command::Initiated {
    engine::command::Initiated::of(wall, agent, caused)
}
