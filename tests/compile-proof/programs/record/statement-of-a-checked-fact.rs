// expect: compiles
// Beside the wrong programs: a statement is made of a checked fact.
pub fn right(fact: base::fact::Fact) -> record::fact::Statement {
    record::fact::Statement::assert(fact)
}
