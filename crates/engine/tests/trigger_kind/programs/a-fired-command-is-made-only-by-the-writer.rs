// expect: E0624 method `command` is private
// The command of a firing is made by the writer from the firing it was given (`Firing::command` is the engine's), so no caller outside
// the engine starts the act of the automation agent with a cause of its choosing.
pub fn wrong(firing: &engine::timed::Firing, wall: base::id::Uuid) {
    let _command = firing.command(wall);
}
