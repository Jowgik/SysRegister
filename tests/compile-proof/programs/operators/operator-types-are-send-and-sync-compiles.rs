// expect: compiles
// Every public type of the operators crate moves between threads and is shared across them (docs/design/rust-properties.md: Send and Sync): a rule is a value the writer reads on its own task.
fn held<T: Send + Sync>() {}
pub fn right() {
    held::<operators::outcome::Outcome>();
    held::<operators::refusal::Refusal>();
    held::<operators::span::TimeSpan>();
    held::<operators::span::AmountSpan>();
    held::<operators::value::Value>();
    held::<operators::value::ValueType>();
    held::<operators::rule::Operator>();
    held::<operators::rule::Operand>();
    held::<operators::rule::Holder>();
    held::<operators::rule::SpanType>();
    held::<operators::rule::Rule>();
    held::<operators::rule::NodeMember<'static>>();
    held::<operators::rule::Filter>();
    held::<operators::rule::Fold>();
    held::<operators::rule::Member<'static>>();
    held::<operators::rule::Context<'static>>();
}
