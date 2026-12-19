// expect: E0004 `ReadRefusal::Moved` not covered
// A match over the refusal names every variant.
pub fn code(refusal: engine::command::refusal::ReadRefusal) -> i32 {
    match refusal {}
}
