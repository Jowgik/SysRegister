// expect: E0624 method `parts` is private
// The call's parts are read by the one encoder inside the engine: no caller reads a call's fields in a form of its own.
pub fn wrong(naming: &engine::grant::Naming) {
    let _parts = naming.parts();
}
