// expect: compiles
// design.md section 3: a node is a unit of the Membership kind. What a followed kind's units are, record units or nodes, is read
// by the engine from the kind the wall holds (`engine::timed::Target::of`); the enum is the engine's own, so no program outside it
// names a target or builds one by its variant.
pub fn wrong() -> engine::timed::Target {
    engine::timed::Target::Node
}
