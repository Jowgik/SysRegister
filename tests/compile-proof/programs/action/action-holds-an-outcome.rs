// expect: E0599 no method named `outcome`
// What a round decided has one home, the transaction: the action holds no outcome.
pub fn wrong(action: &action::Action) -> usize {
    let _outcome = action.outcome();
    0
}
