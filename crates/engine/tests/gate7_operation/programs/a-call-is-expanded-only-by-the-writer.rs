// expect: E0624 method `resolve` is private
// design.md 4.2: a call is expanded in one place, from the kinds a wall holds; `Naming::resolve` is crate-private, so no caller
// expands a call from a kind of its own choosing.
pub fn wrong(naming: &engine::grant::Naming, kinds: &engine::kind_rules::kinds::WallKinds) {
    let _expanded = naming.resolve(kinds);
}
