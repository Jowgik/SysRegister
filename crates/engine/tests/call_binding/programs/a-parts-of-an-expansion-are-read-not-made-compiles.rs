// expect: compiles
// The parts of a call are read apart through `CallMade`'s accessors (`name`, `version`, `arguments`); a caller reads them and makes none.
pub fn read(made: engine::command::CallMade<'_>) -> (usize, i64) {
    (made.name().len() + made.arguments().len(), made.version())
}
