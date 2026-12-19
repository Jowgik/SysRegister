// expect: E0308 arguments to this function are incorrect
// `Declared::between` takes the entity kind version, not a trait any crate may implement: a type a caller makes, whatever it
// claims to declare, is not a kind version and is refused by the compiler.
pub struct Mine;

impl Mine {
    pub fn declares(&self, _measure: base::id::Uuid) -> bool {
        true
    }
}

pub fn wrong(mine: &Mine) -> Option<engine::kind_rules::judge::Declared> {
    engine::kind_rules::judge::Declared::between(loop {}, loop {}, mine, loop {}, mine)
}
