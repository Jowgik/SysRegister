// expect: compiles
// Beside the wrong program: each atom's fact row holds the one fact definition, `Fact`.
pub fn right(trigger: trigger::fact::Row, action: action::fact::Row, transaction: transaction::fact::Row) -> [base::fact::Fact; 3] {
    [trigger.into_fact(), action.into_fact(), transaction.into_fact()]
}
