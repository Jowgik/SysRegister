// expect: compiles
// A caller holding a stance makes its statement by `Statement::of`, matching on no stance (audit A9).
pub fn right(stance: record::fact::Stance, fact: base::fact::Fact) -> record::fact::Statement {
    record::fact::Statement::of(stance, fact)
}
