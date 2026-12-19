// expect: compiles
// Beside a-refusal-of-a-version-not-in-force-has-its-own-case.rs: the match names every refusal of the rules of a kind.
pub fn right(rule: &engine::kind_rules::refusal::Rule) -> i64 {
    use engine::kind_rules::refusal::Rule;
    match rule {
        Rule::StateStepNotAllowed => 1,
        Rule::LegsNotBalanced => 2,
        Rule::TriggerKindCarried => 3,
        Rule::UnitOfNoKindInForce => 4,
        Rule::UnitWithoutKind => 5,
        Rule::VersionRepeated => 6,
        Rule::VersionNotNext => 7,
        Rule::ClassChanged => 8,
        Rule::BodyMalformed => 9,
        Rule::MoveBreaksUnit => 10,
        Rule::NodeStateUnreadable => 11,
        Rule::NodeRuleNotHeld => 12,
        Rule::OperationNotHeld => 13,
        Rule::OperationVersionNotInForce => 16,
        Rule::OperationArgumentsWrong => 14,
        Rule::Unit(_) => 15,
        Rule::UnitArgumentUnknown => 17,
        Rule::UnitArgumentWrongKind => 18,
        Rule::ClosedKindCalledDirect => 19,
        Rule::Firing(_) => 20,
        Rule::Node(_) => 21,
        Rule::DeclaringActAbsent => 22,
        Rule::DeclaringActNotTheVersion => 23,
        Rule::DeclaringBlockHeadNotItsFields => 24,
        Rule::Seal(_) => 25,
        Rule::Action(_) => 26,
        Rule::LinkTargetUnknown => 27,
        Rule::LinkTargetWrongKind => 28,
    }
}
