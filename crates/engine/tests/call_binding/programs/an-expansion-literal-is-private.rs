// expect: E0451 fields `name`, `version` and `arguments` of struct `CallMade` are private
// A call's parts are made by the writer's naming and read through `CallMade`'s accessors, never by a caller's own literal; every part is private.
pub fn wrong() -> engine::command::CallMade<'static> {
    engine::command::CallMade { name: loop {}, version: loop {}, arguments: loop {} }
}
