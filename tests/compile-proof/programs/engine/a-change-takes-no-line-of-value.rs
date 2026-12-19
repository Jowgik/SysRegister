// expect: E0599 no method named `valuing` found for struct `Changing`
// A holding changes only by the paths of a transaction (design.md, section 5): a change states or takes back facts and has no
// line of value to change a holding with.
pub fn wrong() -> engine::command::Changing {
    engine::command::Changing::new(loop {}).valuing(loop {})
}
