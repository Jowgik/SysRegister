// expect: E0308 mismatched types
// A statement is made only of a fact that passed its declaration's check: a bare value, never checked, is not a program.
pub fn wrong(value: base::fact::FactValue) -> record::fact::Statement {
    record::fact::Statement::assert(value)
}
