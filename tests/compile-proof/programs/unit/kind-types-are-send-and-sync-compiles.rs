// expect: compiles
// Every public type of the unit crate moves between threads and is shared across them (docs/design/rust-properties.md: Send and Sync; the writer decides on its own task and the callers wait on theirs). The generated corpus holds each type's own program; this one names them all in one place, so a type added without the property is one line to add and one the compiler refuses.
fn held<T: Send + Sync>() {}
pub fn right() {
    held::<unit::Unit<String>>();
    held::<unit::shelf::Class>();
    held::<unit::shelf::Version<unit::records::Entity>>();
    held::<unit::shelf::Shelf<unit::records::Entity>>();
    held::<unit::records::Entity>();
    held::<unit::records::Sensitivity>();
    held::<unit::records::Leg>();
    held::<unit::membership::Membership>();
    held::<unit::membership::Direction>();
    held::<unit::membership::Pairs>();
    held::<unit::operations::Operation>();
    held::<unit::operations::Bound>();
    held::<unit::operations::Bound>();
    held::<unit::operations::ParameterType>();
    held::<unit::operations::Place>();
    held::<unit::operations::Part>();
    held::<unit::refusal::Refusal>();
    held::<unit::transactions::Transaction>();
    held::<unit::transactions::Effect>();
    held::<unit::transactions::Part>();
    held::<unit::transactions::Atomicity>();
    held::<unit::refusal::Refusal>();
}
