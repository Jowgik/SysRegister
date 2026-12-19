// expect: compiles
// The control of the two programs beside it: a unit the caller holds joins and leaves a node the caller holds.
pub fn right(unit: &record::start::Start, node: &node::Header) -> node::link::Asked {
    node::link::Asked::none().joining(unit, node).leaving(unit, node)
}
