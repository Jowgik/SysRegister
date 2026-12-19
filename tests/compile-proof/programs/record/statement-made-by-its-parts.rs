// expect: E0624 associated function `new` is private
// `Statement::new` is private: a statement is made by `assert` or `retract` of a checked fact, not from an attribute and a value.
pub fn wrong(attribute: record::fact::Attribute, value: base::fact::FactValue) -> record::fact::Statement {
    record::fact::Statement::new(attribute, value, record::fact::Stance::Assert)
}
