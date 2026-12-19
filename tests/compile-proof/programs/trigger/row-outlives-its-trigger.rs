// expect: E0515 cannot return value referencing function parameter `trigger`
// Ownership (docs/design/rust-properties.md): a trigger's row lends the claim, the proof and the facts its trigger owns
// (`Trigger::row -> Row<'_>`), so the store writes them without a copy, and a row cannot outlive the trigger it lends from.
pub fn wrong(trigger: trigger::Trigger) -> trigger::Row<'static> {
    trigger.row()
}
