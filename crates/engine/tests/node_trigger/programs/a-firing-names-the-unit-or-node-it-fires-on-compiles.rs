// expect: compiles
// Beside the wrong program: what a caller may read of a firing, the unit or node it fires on and the agent that acts it.
pub fn right(firing: &engine::timed::Firing) -> (base::id::Uuid, base::id::Uuid) {
    (firing.unit(), firing.agent())
}
