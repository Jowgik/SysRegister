// expect: compiles
// Beside the wrong program: the row lives while the trigger it lends from lives.
pub fn right(trigger: &trigger::Trigger) -> trigger::Row<'_> {
    trigger.row()
}
