// expect: E0277 is not satisfied
// A member is a unit the caller holds, never a bare id: `joining` takes a `Held` unit.
pub fn wrong(id: &base::id::Uuid, node: &node::Header) -> node::link::Asked {
    node::link::Asked::none().joining(id, node)
}
