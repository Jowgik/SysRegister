// expect: compiles
// The types the count rules, the duplicate rule and the mod add to the unit crate move between threads and are shared across them (docs/design/rust-properties.md: Send and Sync).
fn held<T: Send + Sync>() {}
pub fn right() {
    held::<unit::membership::Count>();
    held::<unit::membership::Node>();
    held::<unit::membership::Stating>();
    held::<unit::membership::Duplicates>();
    held::<unit::mods::Mod<unit::membership::Membership>>();
    held::<std::collections::BTreeSet<unit::mods::Change>>();
}
