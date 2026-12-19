// expect: compiles
// The agent kind moves between threads and is shared across them (docs/design/rust-properties.md: Send and Sync), beside kind-types-are-send-and-sync-compiles.rs.
fn held<T: Send + Sync>() {}
pub fn right() {
    held::<unit::agent::Agent>();
    held::<unit::shelf::Version<unit::agent::Agent>>();
    held::<unit::shelf::Shelf<unit::agent::Agent>>();
}
