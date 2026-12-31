//! The four operand properties a developer declares on a kind, each judged by the generic operators and nothing else (docs/research/
//! rule-operands.md): a conditional rule and presence (G03, `Operator::Implies`, `Operand::Check`, `Operand::Present`), a rule that
//! reads a holding or another unit's facts (G02, `Operand::Holding`, the members' folds), a rule over who acts (G16,
//! `Operand::ActAgent`, `Operand::AgentOfEarlier`, `Operand::Stated`) and a gap-free series number (G18, `Fold::Distinct`). Each
//! good case has its refusal beside it, each checked by its variant and its code (core-rules.md, bar 5). No assert macro
//! (clippy.toml): each check returns `Result<(), Failure>`. Tests are named by their bar.

use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::compare::Logical;
use operators::outcome::Outcome;
use operators::refusal::Refusal;
use operators::rule::{Balance, Context, Earlier, Filter, Fold, Holder, Member, NodeMember, Operand, Operator, Rule};
use operators::value::Value;
use std::collections::BTreeSet;
use std::io::Write as _;
use support::failure::Failure;

fn declared(left: Operand, operator: Operator, right: Operand) -> Result<Rule, Refusal> {
    Rule::declared(left, operator, right)
}

#[track_caller]
fn holds(what: &str, got: Result<Outcome, Refusal>) -> Result<(), Failure> {
    match got {
        Ok(Outcome::Holds) => Ok(()),
        other => Err(Failure::unequal("the outcome", &Outcome::Holds, &other).within(what)),
    }
}

#[track_caller]
fn refused(what: &str, got: Result<Outcome, Refusal>, refusal: &Refusal, code: &str) -> Result<(), Failure> {
    match got {
        Ok(Outcome::Refused(found)) if found == *refusal && found.code() == code => Ok(()),
        other => Err(Failure::unrefused(refusal, &other).within(&(what, code))),
    }
}

#[track_caller]
fn errs<T: std::fmt::Debug>(what: &str, got: Result<T, Refusal>, refusal: &Refusal, code: &str) -> Result<(), Failure> {
    match got {
        Err(found) if found == *refusal && found.code() == code => Ok(()),
        other => Err(Failure::unrefused(refusal, &other).within(&(what, code))),
    }
}

fn fact_text(attribute: Uuid, held: &str) -> Result<Fact, Failure> {
    Ok(Fact::of(attribute, FactValue::text(held)?))
}

fn fact_number(attribute: Uuid, held: i64) -> Fact {
    Fact::of(attribute, FactValue::number(held))
}

fn fact_amount(attribute: Uuid, held: i64) -> Result<Fact, Failure> {
    Ok(Fact::of(attribute, FactValue::amount(held)?))
}

fn text_of(attribute: Uuid) -> Operand {
    Operand::Fact { holder: Holder::Unit, attribute, fact_type: FactType::Text }
}

fn number_of(attribute: Uuid) -> Operand {
    Operand::Fact { holder: Holder::Unit, attribute, fact_type: FactType::Number }
}

fn constant_text(held: &str) -> Result<Operand, Failure> {
    Ok(Operand::Constant(FactValue::text(held).map(Value::fact)?))
}

fn unit_context(unit: Uuid, facts: &[Fact]) -> Result<Context<'_>, Refusal> {
    Context::of(unit, facts, &Member::Absent, 1_000)
}

// ---- G03: a conditional rule and presence ----

/// Names a state-conditioned rule uses: `state`, `cancelled_at`, `reason`.
struct Cancel {
    state: Uuid,
    at: Uuid,
    reason: Uuid,
}

impl Cancel {
    fn new() -> Self {
        Self { state: id::issue(), at: id::issue(), reason: id::issue() }
    }

    /// "A cancelled unit states when it was cancelled": the state is `cancelled` implies the fact `at` is present.
    fn required_when_cancelled(&self) -> Result<Rule, Failure> {
        let cancelled = declared(text_of(self.state), Operator::Equal, constant_text("cancelled")?)?;
        Ok(declared(Operand::Check(Box::new(cancelled)), Operator::Implies, Operand::Present { holder: Holder::Unit, attribute: self.at })?)
    }

    /// All or none: `reason` and `at` are both stated or neither is.
    fn all_or_none(&self) -> Result<Rule, Refusal> {
        declared(
            Operand::Present { holder: Holder::Unit, attribute: self.reason },
            Operator::Equal,
            Operand::Present { holder: Holder::Unit, attribute: self.at },
        )
    }
}

#[test]
fn correct_g03_a_fact_is_required_only_when_a_state_holds_jg1332() -> Result<(), Failure> {
    let names = Cancel::new();
    let rule = names.required_when_cancelled()?;
    let unit = id::issue();
    let open = [fact_text(names.state, "open")?];
    holds("open, no time stated: the condition does not hold, nothing is required", rule.check(&unit_context(unit, &open)?))?;
    let cancelled = [fact_text(names.state, "cancelled")?, fact_number(names.at, 5)];
    holds("cancelled with its time", rule.check(&unit_context(unit, &cancelled)?))?;
    let bare = [fact_text(names.state, "cancelled")?];
    refused("cancelled without its time", rule.check(&unit_context(unit, &bare)?), &Refusal::MustImply, "JG1332")?;
    let open_with_time = [fact_text(names.state, "open")?, fact_number(names.at, 5)];
    holds("open with a time stated: the rule requires nothing and forbids nothing", rule.check(&unit_context(unit, &open_with_time)?))
}

#[test]
fn correct_g03_presence_is_all_or_none_jg1300() -> Result<(), Failure> {
    let names = Cancel::new();
    let rule = names.all_or_none()?;
    let unit = id::issue();
    holds("neither stated", rule.check(&unit_context(unit, &[])?))?;
    let both = [fact_text(names.reason, "late")?, fact_number(names.at, 5)];
    holds("both stated", rule.check(&unit_context(unit, &both)?))?;
    let only_reason = [fact_text(names.reason, "late")?];
    refused("the reason alone", rule.check(&unit_context(unit, &only_reason)?), &Refusal::MustBeEqual, "JG1300")?;
    let only_time = [fact_number(names.at, 5)];
    refused("the time alone", rule.check(&unit_context(unit, &only_time)?), &Refusal::MustBeEqual, "JG1300")
}

#[test]
fn correct_g03_unless_a_flag_holds_and_the_right_is_read_only_when_the_condition_holds() -> Result<(), Failure> {
    let (price, ask, confirmed) = (id::issue(), id::issue(), id::issue());
    let below = declared(number_of(price), Operator::LessThan, number_of(ask))?;
    let flag = Operand::Fact { holder: Holder::Unit, attribute: confirmed, fact_type: FactType::YesNo };
    let rule = declared(Operand::Check(Box::new(below)), Operator::Implies, flag)?;
    let unit = id::issue();
    let sold_below = [fact_number(price, 5), fact_number(ask, 10), Fact::of(confirmed, FactValue::yes_no(true))];
    holds("below the asking, confirmed", rule.check(&unit_context(unit, &sold_below)?))?;
    let unconfirmed = [fact_number(price, 5), fact_number(ask, 10), Fact::of(confirmed, FactValue::yes_no(false))];
    refused("below the asking, not confirmed", rule.check(&unit_context(unit, &unconfirmed)?), &Refusal::MustImply, "JG1332")?;
    let at_ask = [fact_number(price, 10), fact_number(ask, 10)];
    holds("at the asking, the flag is never read, so its absence is no refusal", rule.check(&unit_context(unit, &at_ask)?))?;
    let below_no_flag = [fact_number(price, 5), fact_number(ask, 10)];
    errs("below the asking and the flag absent: refused, never assumed", rule.check(&unit_context(unit, &below_no_flag)?), &Refusal::FactMissing, "JG1325")
}

#[test]
fn correct_g03_a_condition_that_cannot_be_read_is_an_error_and_never_a_pass() -> Result<(), Failure> {
    let names = Cancel::new();
    let rule = names.required_when_cancelled()?;
    errs("the state is not stated", rule.check(&unit_context(id::issue(), &[])?), &Refusal::FactMissing, "JG1325")?;
    let wrong = [fact_number(names.state, 3)];
    errs("the state is stated as a number", rule.check(&unit_context(id::issue(), &wrong)?), &Refusal::FactTypeWrong, "JG1326")
}

#[test]
fn enforced_g03_a_rule_that_implies_over_other_than_yes_or_no_is_refused_when_declared() -> Result<(), Failure> {
    let (a, b) = (id::issue(), id::issue());
    errs("numbers", Rule::declared(number_of(a), Operator::Implies, number_of(b)), &Refusal::OperatorNotForType, "JG1322")?;
    errs(
        "a yes or no against a number",
        Rule::declared(Operand::Present { holder: Holder::Unit, attribute: a }, Operator::Implies, number_of(b)),
        &Refusal::OperandTypesDiffer,
        "JG1323",
    )?;
    errs("a peer's presence outside a pair rule", Rule::declared(Operand::Present { holder: Holder::Peer, attribute: a }, Operator::Equal, Operand::Present { holder: Holder::Unit, attribute: b }), &Refusal::NodeRuleNeedsMemberSpan, "JG1327")
}

#[test]
fn correct_g03_implies_is_the_truth_table_of_a_yes_or_no_and_no_other_type_takes_it() -> Result<(), Failure> {
    holds("no implies no", Ok(Logical::implies(false, false)))?;
    holds("no implies yes", Ok(Logical::implies(false, true)))?;
    holds("yes implies yes", Ok(Logical::implies(true, true)))?;
    refused("yes implies no", Ok(Logical::implies(true, false)), &Refusal::MustImply, "JG1332")?;
    if !true.holds() || false.holds() {
        return Err(Failure::unequal("Logical::holds of yes and of no", &(true, false), &(true.holds(), false.holds())));
    }
    Ok(())
}

// ---- G02: a holding, and another unit's facts through the node ----

#[test]
fn correct_g02_a_rule_reads_what_a_unit_holds_in_a_measure_jg1303() -> Result<(), Failure> {
    let (limit, measure) = (id::issue(), id::issue());
    let holding = Operand::Holding { holder: Holder::Unit, measure };
    let rule = declared(holding, Operator::LessThanOrEqual, Operand::Fact { holder: Holder::Unit, attribute: limit, fact_type: FactType::Amount })?;
    let unit = id::issue();
    let facts = [fact_amount(limit, 100)?];
    let within = [Balance::of(unit, measure, 100)];
    holds("a holding at its limit", rule.check(&unit_context(unit, &facts)?.with_balances(&within)))?;
    let over = [Balance::of(unit, measure, 101)];
    refused("a holding over its limit", rule.check(&unit_context(unit, &facts)?.with_balances(&over)), &Refusal::MustBeLessOrEqual, "JG1303")?;
    let other_unit = [Balance::of(id::issue(), measure, 5)];
    errs("another unit's holding is not this unit's", rule.check(&unit_context(unit, &facts)?.with_balances(&other_unit)), &Refusal::HoldingMissing, "JG1336")?;
    let other_measure = [Balance::of(unit, id::issue(), 5)];
    errs("a holding in another measure", rule.check(&unit_context(unit, &facts)?.with_balances(&other_measure)), &Refusal::HoldingMissing, "JG1336")?;
    errs("holdings never given", rule.check(&unit_context(unit, &facts)?), &Refusal::HoldingsNotGiven, "JG1335")
}

#[test]
fn correct_g02_the_holding_of_a_member_is_read_by_the_member_it_names() -> Result<(), Failure> {
    let (measure, unit, member) = (id::issue(), id::issue(), id::issue());
    let rule = declared(Operand::Holding { holder: Holder::Member, measure }, Operator::GreaterThanOrEqual, Operand::Constant(FactValue::amount(0).map(Value::fact)?))?;
    let held = [Balance::of(member, measure, 3)];
    let facts: [Fact; 0] = [];
    let present = Context::of(unit, &facts, &Member::Present { id: member, facts: &facts }, 1_000)?.with_balances(&held);
    holds("the member holds 3", rule.check(&present))?;
    let owing = [Balance::of(member, measure, -3)];
    let present = Context::of(unit, &facts, &Member::Present { id: member, facts: &facts }, 1_000)?.with_balances(&owing);
    refused("the member owes 3", rule.check(&present), &Refusal::MustBeGreaterOrEqual, "JG1305")?;
    let absent = unit_context(unit, &facts)?.with_balances(&held);
    errs("no member in the context", rule.check(&absent), &Refusal::MemberNotGiven, "JG1346")
}

#[test]
fn correct_g02_another_units_facts_are_read_through_the_node_with_no_operand_of_their_own() -> Result<(), Failure> {
    let (price, asking) = (id::issue(), id::issue());
    let sale_price = Operand::Fold { function: Fold::Maximum, attribute: price, fact_type: FactType::Number, filter: Filter::all().of_kind("sale")? };
    let vehicle_asking = Operand::Fold { function: Fold::Maximum, attribute: asking, fact_type: FactType::Number, filter: Filter::all().of_kind("vehicle")? };
    let rule = declared(sale_price, Operator::LessThanOrEqual, vehicle_asking)?;
    let (node, sale, vehicle) = (id::issue(), id::issue(), id::issue());
    let sale_facts = [fact_number(price, 90)];
    let vehicle_facts = [fact_number(asking, 100)];
    let members = [NodeMember::of(sale, "sale", "agreed", &sale_facts), NodeMember::of(vehicle, "vehicle", "reserved", &vehicle_facts)];
    let context = Context::of_node(node, &[], &members, 1_000)?;
    holds("the sale's price below the vehicle's asking", rule.check(&context))?;
    let high_facts = [fact_number(price, 101)];
    let members = [NodeMember::of(sale, "sale", "agreed", &high_facts), NodeMember::of(vehicle, "vehicle", "reserved", &vehicle_facts)];
    let context = Context::of_node(node, &[], &members, 1_000)?;
    refused("the sale's price above the vehicle's asking", rule.check(&context), &Refusal::MustBeLessOrEqual, "JG1303")
}

#[test]
fn enforced_g02_a_holding_of_a_peer_is_refused_when_declared() -> Result<(), Failure> {
    errs(
        "a peer's holding",
        Rule::declared(Operand::Holding { holder: Holder::Peer, measure: id::issue() }, Operator::Equal, Operand::Constant(FactValue::amount(0).map(Value::fact)?)),
        &Refusal::NodeRuleNeedsMemberSpan,
        "JG1327",
    )?;
    errs(
        "a holding against a number",
        Rule::declared(Operand::Holding { holder: Holder::Unit, measure: id::issue() }, Operator::Equal, Operand::Constant(Value::fact(FactValue::number(0)))),
        &Refusal::OperandTypesDiffer,
        "JG1323",
    )
}

// ---- G16: two agents differ ----

struct Approval {
    request: Uuid,
    approval: Uuid,
}

impl Approval {
    fn new() -> Self {
        Self { request: id::issue(), approval: id::issue() }
    }

    /// The agent of this act differs from the agent of the act that last asserted the request.
    fn differs(&self) -> Result<Rule, Refusal> {
        declared(Operand::ActAgent, Operator::NotEqual, Operand::AgentOfEarlier { holder: Holder::Unit, attribute: self.request })
    }

    /// Only an act that states the approval is held to it: maker-checker as data.
    fn checked(&self) -> Result<Rule, Refusal> {
        let differs = self.differs()?;
        declared(Operand::Stated(self.approval), Operator::Implies, Operand::Check(Box::new(differs)))
    }
}

#[test]
fn correct_g16_the_agent_of_this_act_differs_from_the_agent_of_an_earlier_act_jg1301() -> Result<(), Failure> {
    let names = Approval::new();
    let rule = names.differs()?;
    let (unit, maker, checker) = (id::issue(), id::issue(), id::issue());
    let earlier = [Earlier::of(unit, names.request, maker)];
    let facts: [Fact; 0] = [];
    holds("a checker other than the maker", rule.check(&unit_context(unit, &facts)?.with_act(checker, BTreeSet::new(), &earlier)))?;
    refused("the maker checks their own act", rule.check(&unit_context(unit, &facts)?.with_act(maker, BTreeSet::new(), &earlier)), &Refusal::MustDiffer, "JG1301")?;
    errs("no earlier act asserted the request", rule.check(&unit_context(unit, &facts)?.with_act(checker, BTreeSet::new(), &[])), &Refusal::NoEarlierAct, "JG1334")?;
    let about_another = [Earlier::of(id::issue(), names.request, maker)];
    errs("an earlier act on another unit is not this unit's", rule.check(&unit_context(unit, &facts)?.with_act(maker, BTreeSet::new(), &about_another)), &Refusal::NoEarlierAct, "JG1334")?;
    errs("no act given to the context", rule.check(&unit_context(unit, &facts)?), &Refusal::ActNotGiven, "JG1333")
}

#[test]
fn correct_g16_only_an_act_that_states_the_approval_is_held_to_it() -> Result<(), Failure> {
    let names = Approval::new();
    let rule = names.checked()?;
    let (unit, maker, checker) = (id::issue(), id::issue(), id::issue());
    let earlier = [Earlier::of(unit, names.request, maker)];
    let facts: [Fact; 0] = [];
    let approving = [names.approval];
    holds("the maker's own later edit states no approval, so no earlier act is read", rule.check(&unit_context(unit, &facts)?.with_act(maker, BTreeSet::new(), &[])))?;
    holds("another agent approves", rule.check(&unit_context(unit, &facts)?.with_act(checker, approving.iter().copied().collect(), &earlier)))?;
    refused("the maker approves", rule.check(&unit_context(unit, &facts)?.with_act(maker, approving.iter().copied().collect(), &earlier)), &Refusal::MustImply, "JG1332")
}

#[test]
fn enforced_g16_a_rule_over_agents_is_declared_only_over_ids_and_never_over_a_peer() -> Result<(), Failure> {
    let attribute = id::issue();
    errs("an agent against a number", Rule::declared(Operand::ActAgent, Operator::Equal, Operand::Constant(Value::fact(FactValue::number(1)))), &Refusal::OperandTypesDiffer, "JG1323")?;
    errs("an agent ordered against an agent is allowed by the order of ids only, not as a yes or no", Rule::declared(Operand::ActAgent, Operator::Implies, Operand::ActAgent), &Refusal::OperatorNotForType, "JG1322")?;
    errs(
        "the agent of a peer's earlier act",
        Rule::declared(Operand::ActAgent, Operator::NotEqual, Operand::AgentOfEarlier { holder: Holder::Peer, attribute }),
        &Refusal::NodeRuleNeedsMemberSpan,
        "JG1327",
    )
}

// ---- G18: a gap-free series number ----

struct Series {
    number: Uuid,
}

impl Series {
    fn new() -> Self {
        Self { number: id::issue() }
    }

    fn fold(&self, function: Fold, filter: Filter) -> Operand {
        Operand::Fold { function, attribute: self.number, fact_type: FactType::Number, filter }
    }

    /// The three rules that make the numbers of the members the filter takes exactly 1 to their count: the lowest is at least 1, the
    /// highest is the count and the count of different numbers is the count.
    fn rules(&self, filter: &Filter) -> Result<Vec<Rule>, Failure> {
        Ok(vec![
            declared(self.fold(Fold::Minimum, filter.clone()), Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::number(1))))?,
            declared(self.fold(Fold::Maximum, filter.clone()), Operator::Equal, Operand::Count(filter.clone()))?,
            declared(self.fold(Fold::Distinct, filter.clone()), Operator::Equal, Operand::Count(filter.clone()))?,
        ])
    }

    /// The same three, each read only when the series holds a member: an empty series is gap-free.
    fn rules_when_not_empty(&self, filter: &Filter) -> Result<Vec<Rule>, Failure> {
        let not_empty = declared(Operand::Count(filter.clone()), Operator::GreaterThan, Operand::Constant(Value::fact(FactValue::number(0))))?;
        let mut guarded = Vec::new();
        for rule in self.rules(filter)? {
            guarded.push(declared(Operand::Check(Box::new(not_empty.clone())), Operator::Implies, Operand::Check(Box::new(rule)))?);
        }
        Ok(guarded)
    }
}

/// The first refusal of the rules over a series whose invoices hold `numbers`, each in the state of the same index.
fn judged_series(series: &Series, rules: &[Rule], numbers: &[(i64, &str)]) -> Result<Vec<Result<Outcome, Refusal>>, Failure> {
    let facts: Vec<[Fact; 1]> = numbers.iter().map(|(held, _state)| [fact_number(series.number, *held)]).collect();
    let members: Vec<NodeMember<'_>> = numbers.iter().zip(facts.iter()).map(|((_held, state), each)| NodeMember::of(id::issue(), "invoice", state, each)).collect();
    let context = Context::of_node(id::issue(), &[], &members, 1_000)?;
    Ok(rules.iter().map(|rule| rule.check(&context)).collect())
}

fn first_refusal(results: &[Result<Outcome, Refusal>]) -> Result<Option<Refusal>, Failure> {
    for result in results {
        match result {
            Ok(Outcome::Holds) => {}
            Ok(Outcome::Refused(refusal)) => return Ok(Some(refusal.clone())),
            Err(error) => return Err(Failure::from(error.clone())),
        }
    }
    Ok(None)
}

/// A series of invoices, each `(number, state)`, and the first refusal wanted of the three rules.
struct Numbered {
    what: &'static str,
    numbers: &'static [(i64, &'static str)],
    want: Option<Refusal>,
}

#[test]
fn correct_g18_the_numbers_of_a_series_are_one_to_its_count_with_no_gap_and_no_repeat() -> Result<(), Failure> {
    let series = Series::new();
    let rules = series.rules(&Filter::all())?;
    let cases = [
        Numbered { what: "1 to 3", numbers: &[(1, "issued"), (2, "issued"), (3, "issued")], want: None },
        Numbered { what: "in another order", numbers: &[(3, "issued"), (1, "issued"), (2, "issued")], want: None },
        Numbered { what: "a gap, the 3 missing", numbers: &[(1, "issued"), (2, "issued"), (4, "issued")], want: Some(Refusal::MustBeEqual) },
        Numbered { what: "a repeat", numbers: &[(1, "issued"), (2, "issued"), (2, "issued")], want: Some(Refusal::MustBeEqual) },
        Numbered { what: "starting at 2", numbers: &[(2, "issued"), (3, "issued"), (4, "issued")], want: Some(Refusal::MustBeEqual) },
        Numbered { what: "a zero", numbers: &[(0, "issued"), (1, "issued")], want: Some(Refusal::MustBeGreaterOrEqual) },
        Numbered { what: "one, number 1", numbers: &[(1, "issued")], want: None },
    ];
    for case in cases {
        let got = first_refusal(&judged_series(&series, &rules, case.numbers)?)?;
        if got != case.want {
            return Err(Failure::unequal("the first refusal of the series", &case.want, &got).within(case.what));
        }
    }
    let gap = judged_series(&series, &rules, &[(1, "issued"), (3, "issued")])?;
    refused("the gap is refused by the highest not equalling the count", gap.get(1).cloned().ok_or_else(|| Failure::missing("second rule", &gap))?, &Refusal::MustBeEqual, "JG1300")
}

#[test]
fn correct_g18_a_series_is_the_members_the_filter_takes_and_an_empty_series_refuses_only_when_asked_to() -> Result<(), Failure> {
    let series = Series::new();
    let issued = Filter::all().in_state("issued")?;
    let rules = series.rules(&issued)?;
    let with_draft = judged_series(&series, &rules, &[(1, "issued"), (2, "issued"), (7, "draft")])?;
    if first_refusal(&with_draft)?.is_some() {
        return Err(Failure::unequal("the refusals of a series beside a draft outside it", &None::<Refusal>, &with_draft));
    }
    let empty = judged_series(&series, &rules, &[(7, "draft")])?;
    match empty.get(1) {
        Some(Err(Refusal::NoMembers)) => {}
        other => return Err(Failure::unrefused(&Refusal::NoMembers, &other).within("an empty series, read bare")),
    }
    let guarded = series.rules_when_not_empty(&issued)?;
    let empty = judged_series(&series, &guarded, &[(7, "draft")])?;
    if first_refusal(&empty)?.is_some() {
        return Err(Failure::unequal("the refusals of an empty series by rules guarded by its count", &None::<Refusal>, &empty));
    }
    let gap = judged_series(&series, &guarded, &[(1, "issued"), (3, "issued")])?;
    if first_refusal(&gap)? != Some(Refusal::MustImply) {
        return Err(Failure::unrefused(&Refusal::MustImply, &gap).within("a gap under the guarded rules"));
    }
    Ok(())
}

#[test]
fn enforced_g18_a_distinct_count_is_declared_only_over_a_type_it_can_count_jg1331() -> Result<(), Failure> {
    let attribute = id::issue();
    errs(
        "text",
        Rule::declared(
            Operand::Fold { function: Fold::Distinct, attribute, fact_type: FactType::Text, filter: Filter::all() },
            Operator::Equal,
            Operand::Count(Filter::all()),
        ),
        &Refusal::FoldNotForType,
        "JG1331",
    )?;
    let counted = Rule::declared(Operand::Fold { function: Fold::Distinct, attribute, fact_type: FactType::Amount, filter: Filter::all() }, Operator::Equal, Operand::Count(Filter::all()));
    counted.map(|_rule| ())?;
    errs(
        "a count of different values is a number, so it is not an amount",
        Rule::declared(
            Operand::Fold { function: Fold::Distinct, attribute, fact_type: FactType::Number, filter: Filter::all() },
            Operator::Equal,
            Operand::Constant(FactValue::amount(3).map(Value::fact)?),
        ),
        &Refusal::OperandTypesDiffer,
        "JG1323",
    )
}

// ---- the bars the operators answer by themselves ----

fn every_rule() -> Result<Vec<Rule>, Failure> {
    let cancel = Cancel::new();
    let approval = Approval::new();
    let series = Series::new();
    let mut rules = vec![cancel.required_when_cancelled()?, cancel.all_or_none()?, approval.checked()?, approval.differs()?];
    rules.extend(series.rules(&Filter::all())?);
    Ok(rules)
}

#[test]
fn immutable_no_check_changes_a_rule_a_fact_or_a_member_it_reads() -> Result<(), Failure> {
    let names = Cancel::new();
    let rule = names.required_when_cancelled()?;
    let facts = [fact_text(names.state, "cancelled")?];
    let (rule_before, facts_before) = (rule.clone(), facts.clone());
    let _outcome = rule.check(&unit_context(id::issue(), &facts)?);
    if rule != rule_before || facts != facts_before {
        return Err(Failure::unequal("the rule and the facts after a check", &(&rule_before, &facts_before), &(&rule, &facts)));
    }
    let series = Series::new();
    let rules = series.rules(&Filter::all())?;
    let before = rules.clone();
    let _judged = judged_series(&series, &rules, &[(1, "issued"), (3, "issued")])?;
    if rules != before {
        return Err(Failure::unequal("the series rules after a check", &before, &rules));
    }
    Ok(())
}

#[test]
fn deterministic_the_same_operands_give_the_same_outcome_every_time_and_the_order_of_members_changes_nothing() -> Result<(), Failure> {
    let series = Series::new();
    let rules = series.rules(&Filter::all())?;
    let forward = [(1, "issued"), (2, "issued"), (4, "issued")];
    let reversed = [(4, "issued"), (2, "issued"), (1, "issued")];
    let first = judged_series(&series, &rules, &forward)?;
    for _round in 0_i32..1_000_i32 {
        let again = judged_series(&series, &rules, &forward)?;
        if again != first {
            return Err(Failure::unequal("the outcomes of the same members", &first, &again));
        }
    }
    let turned = judged_series(&series, &rules, &reversed)?;
    if turned != first {
        return Err(Failure::unequal("the outcomes of the members in another order", &first, &turned));
    }
    let names = Approval::new();
    let rule = names.differs()?;
    let (unit, agent) = (id::issue(), id::issue());
    let earlier = [Earlier::of(unit, names.request, agent)];
    let facts: [Fact; 0] = [];
    let one = rule.check(&unit_context(unit, &facts)?.with_act(agent, BTreeSet::new(), &earlier));
    let other = rule.check(&unit_context(unit, &facts)?.with_act(agent, BTreeSet::new(), &earlier));
    if one != other {
        return Err(Failure::unequal("an agent rule's outcome of one act", &one, &other));
    }
    let measure = id::issue();
    let holding = declared(Operand::Holding { holder: Holder::Unit, measure }, Operator::LessThanOrEqual, Operand::Constant(FactValue::amount(10).map(Value::fact)?))?;
    let held = [Balance::of(unit, measure, 11)];
    for _round in 0_i32..1_000_i32 {
        refused("a holding over its limit, every time", holding.check(&unit_context(unit, &facts)?.with_balances(&held)), &Refusal::MustBeLessOrEqual, "JG1303")?;
    }
    Ok(())
}

#[test]
fn ssot_a_rule_is_made_only_by_its_one_door_and_equal_declarations_are_equal_values() -> Result<(), Failure> {
    let (one, other) = (Cancel::new(), Cancel::new());
    if one.required_when_cancelled()? == other.required_when_cancelled()? {
        return Err(Failure::missing("difference between rules over different attributes", &one.required_when_cancelled()?));
    }
    let (left, right) = (one.required_when_cancelled()?, one.required_when_cancelled()?);
    if left != right {
        return Err(Failure::unequal("one declaration made twice", &left, &right));
    }
    Ok(())
}

#[test]
fn correct_every_new_refusal_has_its_own_code_unique_among_the_operators() -> Result<(), Failure> {
    let new = [
        (Refusal::MustImply, "JG1332"),
        (Refusal::ActNotGiven, "JG1333"),
        (Refusal::NoEarlierAct, "JG1334"),
        (Refusal::HoldingsNotGiven, "JG1335"),
        (Refusal::HoldingMissing, "JG1336"),
    ];
    for (refusal, code) in new.clone() {
        if refusal.code() != code {
            return Err(Failure::unequal("the refusal's code", code, refusal.code()).within(&refusal));
        }
    }
    let used = [
        Refusal::MustBeEqual,
        Refusal::MustDiffer,
        Refusal::MustBeLess,
        Refusal::MustBeLessOrEqual,
        Refusal::MustBeGreater,
        Refusal::MustBeGreaterOrEqual,
        Refusal::MustBeBetween,
        Refusal::MustOverlap,
        Refusal::MustBeDisjoint,
        Refusal::MustContain,
        Refusal::MustBeAdjacent,
        Refusal::MembersOverlap,
        Refusal::SpanNotAscending,
        Refusal::BoundsNotAscending,
        Refusal::OperatorNotForType,
        Refusal::OperandTypesDiffer,
        Refusal::BoundsMisplaced,
        Refusal::FactMissing,
        Refusal::FactTypeWrong,
        Refusal::NodeRuleNeedsMemberSpan,
        Refusal::OperatorUnknown,
        Refusal::SumOverflows,
        Refusal::NoMembers,
        Refusal::FoldNotForType,
    ];
    for (refusal, code) in new {
        if used.iter().any(|old| old.code() == code) {
            return Err(Failure::missing("code no older refusal has", &(&refusal, code)));
        }
    }
    Ok(())
}

#[test]
fn correct_the_operator_numbers_round_trip_and_implies_is_13_because_the_existing_test_holds_12_unnamed() -> Result<(), Failure> {
    if Operator::Implies.number() != 13 {
        return Err(Failure::unequal("the number of Implies", &13, &Operator::Implies.number()));
    }
    match Operator::from_number(13) {
        Ok(Operator::Implies) => {}
        other => return Err(Failure::unequal("the operator of the number 13", &Operator::Implies, &other)),
    }
    errs("14 names no operator", Operator::from_number(14), &Refusal::OperatorUnknown, "JG1328")
}

#[test]
fn load_checks_per_second_of_the_new_operands_are_printed_with_the_host_load() -> Result<(), Failure> {
    let rules = every_rule()?;
    let names = Cancel::new();
    let rule = names.required_when_cancelled()?;
    let facts = [fact_text(names.state, "cancelled")?, fact_number(names.at, 5)];
    let unit = id::issue();
    let rounds = 100_000_u32;
    let started = std::time::Instant::now();
    for _round in 0..rounds {
        holds("load", rule.check(&unit_context(unit, &facts)?))?;
    }
    let elapsed = started.elapsed();
    let per = elapsed.as_nanos().checked_div(u128::from(rounds)).ok_or_else(|| Failure::missing("round run", &rounds))?;
    let load = std::fs::read_to_string("/proc/loadavg")?;
    writeln!(std::io::stdout().lock(), "load: {rounds} conditional checks in {elapsed:?}, {per} ns per check; {} rules built; host load average {}", rules.len(), load.trim())?;
    let series = Series::new();
    let series_rules = series.rules(&Filter::all())?;
    let numbers: Vec<(i64, &str)> = (1..=10_000_i64).map(|each| (each, "issued")).collect();
    let started = std::time::Instant::now();
    let results = judged_series(&series, &series_rules, &numbers)?;
    let elapsed = started.elapsed();
    if first_refusal(&results)?.is_some() {
        return Err(Failure::unequal("the refusals of a series of 1 to 10,000", &None::<Refusal>, &results));
    }
    writeln!(std::io::stdout().lock(), "load: a series of {} invoices judged by 3 rules in {elapsed:?}; host load average {}", numbers.len(), load.trim())?;
    let approval = Approval::new();
    let two_people = approval.checked()?;
    let (maker, checker) = (id::issue(), id::issue());
    let earlier = [Earlier::of(unit, approval.request, maker)];
    let asserting = [approval.approval];
    let started = std::time::Instant::now();
    for _round in 0..rounds {
        holds("load", two_people.check(&unit_context(unit, &[])?.with_act(checker, asserting.iter().copied().collect(), &earlier)))?;
    }
    let elapsed = started.elapsed();
    writeln!(std::io::stdout().lock(), "load: {rounds} maker-checker checks in {elapsed:?}, {} ns per check; host load average {}", elapsed.as_nanos().checked_div(u128::from(rounds)).ok_or_else(|| Failure::missing("round run", &rounds))?, load.trim())?;
    let measure = id::issue();
    let holding = declared(Operand::Holding { holder: Holder::Unit, measure }, Operator::LessThanOrEqual, Operand::Constant(FactValue::amount(10).map(Value::fact)?))?;
    let balances = [Balance::of(unit, measure, 5)];
    let started = std::time::Instant::now();
    for _round in 0..rounds {
        holds("load", holding.check(&unit_context(unit, &[])?.with_balances(&balances)))?;
    }
    let elapsed = started.elapsed();
    writeln!(std::io::stdout().lock(), "load: {rounds} holding checks in {elapsed:?}, {} ns per check; host load average {}", elapsed.as_nanos().checked_div(u128::from(rounds)).ok_or_else(|| Failure::missing("round run", &rounds))?, load.trim())?;
    Ok(())
}
