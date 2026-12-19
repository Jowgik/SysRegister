// expect: E0004 non-exhaustive patterns
pub fn name(fold: operators::rule::Fold) -> &'static str {
    match fold {
        operators::rule::Fold::Sum => "sum",
        operators::rule::Fold::Minimum => "minimum",
        operators::rule::Fold::Maximum => "maximum",
    }
}
