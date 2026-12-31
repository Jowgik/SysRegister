// expect: E0451 fields `fact` and `stance` of struct `Statement` are private
// A statement is made by `assert` or `retract` of a checked fact, never from its private fields.
pub fn wrong(fact: base::fact::Fact, stance: record::fact::Stance) -> record::fact::Statement {
    record::fact::Statement { fact, stance }
}
