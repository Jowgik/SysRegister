// expect: compiles
// Beside the wrong programs: what a caller may read of a firing, its cause and the automation agent that acts it.
pub fn right(firing: &engine::timed::Firing) -> (base::id::Uuid, &trigger::source::Caused) {
    (firing.agent(), firing.caused())
}
