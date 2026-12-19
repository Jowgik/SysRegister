// expect: E0004 non-exhaustive patterns
// The rules a kind holds an act to are a closed set (`Rule`, one code each): a match over them that leaves a cause out is not a program, so a refusal of a move (`MoveBreaksUnit`) cannot be left unhandled.
pub fn wrong(rule: engine::kind_rules::refusal::Rule) -> i64 {
    use engine::kind_rules::refusal::Rule;
    match rule {
        Rule::StateStepNotAllowed => 1,
        Rule::LegsNotBalanced => 2,
        Rule::UnitOfNoKindInForce => 3,
        Rule::UnitWithoutKind => 4,
        Rule::TriggerKindCarried => 5,
        Rule::VersionRepeated => 6,
        Rule::VersionNotNext => 7,
        Rule::ClassChanged => 8,
        Rule::BodyMalformed => 9,
        Rule::NodeStateUnreadable => 10,
        Rule::NodeRuleNotHeld => 11,
        Rule::OperationNotHeld => 12,
        Rule::OperationVersionNotInForce => 13,
        Rule::OperationArgumentsWrong => 14,
        Rule::Unit(_) => 15,
        Rule::UnitArgumentUnknown => 16,
        Rule::UnitArgumentWrongKind => 17,
        Rule::ClosedKindCalledDirect => 18,
        Rule::Firing(_) => 19,
        Rule::Node(_) => 20,
        Rule::DeclaringActAbsent => 21,
        Rule::DeclaringActNotTheVersion => 22,
        Rule::DeclaringBlockHeadNotItsFields => 23,
        Rule::Seal(_) => 24,
        Rule::Action(_) => 25,
    }
}
