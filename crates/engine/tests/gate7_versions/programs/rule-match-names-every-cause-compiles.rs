// expect: compiles
// Beside rule-match-leaves-a-cause-out.rs: the same match with every cause named.
use engine::kind_rules::refusal::Rule;
pub fn right(rule: Rule) -> i64 {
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
        Rule::MoveBreaksUnit => 10,
        Rule::NodeStateUnreadable => 11,
        Rule::NodeRuleNotHeld => 12,
        Rule::OperationNotHeld => 13,
        Rule::OperationVersionNotInForce => 14,
        Rule::OperationArgumentsWrong => 15,
        Rule::Unit(_) => 16,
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
