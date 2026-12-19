// expect: compiles
// Beside the wrong program of this crate: the agent, action, origin and key a proven trigger names are the unit's own `Uuid`,
// whose sixteen bytes are read directly; what stands behind the trigger, the key that signed it or the wall that caused it, too.
pub fn right(trigger: &trigger::Trigger) -> usize {
    let behind = match trigger.proof().behind() {
        trigger::source::Behind::Key(id) | trigger::source::Behind::Wall(id) => id,
    };
    trigger.agent().as_bytes().len() + trigger.action().as_bytes().len() + trigger.origin().as_bytes().len() + behind.as_bytes().len()
}
