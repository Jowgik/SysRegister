// expect: E0624 associated function `parse` is private
// Option D: an action's id, wall and time are set once, by its act, from its trigger and its transaction; code outside the
// crate cannot make an action from an id, a wall and a time of its own choosing.
pub fn wrong(id: base::id::Uuid, by: &transaction::Header<engine::cause::Cause, base::mark::Lent>) -> Result<action::Action, action::refusal::Refusal> {
    action::Action::parse(
        by,
        id,
        id,
        action::operation::Called::NoSingleOne,
        action::operation::Level::Unit,
        engine::declaration::fact::CheckedFacts::None,
    )
}
