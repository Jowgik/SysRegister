//! An operation kind whose expansion varies with what a call gives (ADR 0018): a list repeated by an `each`, an optional parameter whose
//! presence guards a step, and a nested call. Each refusal stands beside the good case it differs from in one place, so it cannot pass
//! for another reason. The writer's own part, the grants and the replay, is `crates/engine/tests/variable_operations`.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use std::collections::{BTreeMap, BTreeSet};
use support::failure::Failure;
use transaction::refusal::Refusal as TransactionRefusal;
use unit::operations::chain::DEPTH;
use unit::operations::{Action, Arguments, Bound, Chain, Flat, Item, Nested, Once, Operation, Parameter, ParameterType, Part, Place, Source, Step};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::{Shelf, Stored};

/// The kind of the units these operations start.
const LINE: &str = "line";
/// The kind of the units these operations are handed.
const ORDER: &str = "order";

fn text() -> ParameterType {
    ParameterType::Fact(FactType::Text)
}

fn order() -> ParameterType {
    ParameterType::Unit(String::from(ORDER))
}

fn word(value: &str) -> Result<FactValue, Refusal> {
    Ok(FactValue::text(value)?)
}

/// The step `bound` that always runs.
fn always(bound: Result<Bound, Refusal>) -> Result<Step, Refusal> {
    Ok(Step::from(bound?))
}

/// The step `bound` that runs when `parameter` is given.
fn when(parameter: &str, bound: Result<Bound, Refusal>) -> Result<Step, Refusal> {
    Ok(Step::Once(Once::when(parameter, Action::Primitive(bound?))?))
}

/// The call of `operation` with `arguments`, as a step's action.
fn calls(operation: &str, arguments: &[(&str, &str)]) -> Result<Action, Refusal> {
    Ok(Action::Call(Nested::of(operation, arguments)?))
}

/// The refusal `got` gives, or that it gave none.
fn refused<T>(got: Result<T, Refusal>, want: &Refusal, code: &str, what: &str) -> Result<(), Failure> {
    match got {
        Err(refusal) if refusal == *want && refusal.code() == code => Ok(()),
        Err(refusal) => Err(Failure::unrefused(want, &refusal).within(&(what, code))),
        Ok(_) => Err(Failure::unrefused(want, "it was taken").within(&(what, code))),
    }
}

/// The operation kinds of a wall by name, each called by its name.
struct Held(BTreeMap<String, Operation>);

impl Held {
    fn of(kinds: Vec<(&str, Operation)>) -> Self {
        Self(kinds.into_iter().map(|(name, kind)| (name.to_owned(), kind)).collect())
    }

    fn chain(&self, name: &str) -> Result<Chain<'_>, Refusal> {
        Chain::of(self.0.get(name).ok_or(Refusal::CalledNotHeld)?, |called| self.0.get(called))
    }

    fn call(&self, name: &str, arguments: &Arguments) -> Result<Flat, Refusal> {
        self.chain(name)?.call(arguments)
    }
}

/// The attributes the kinds here state.
struct Names {
    title: Uuid,
    note: Uuid,
}

impl Names {
    fn new() -> Self {
        Self { title: id::issue(), note: id::issue() }
    }

    /// An operation that starts one line for each item of `lines`, stating the item's `title`.
    fn lines(&self) -> Result<Operation, Refusal> {
        let fields = BTreeMap::from([(String::from("title"), text())]);
        let start = Once::Always(Action::Primitive(Bound::start("made", LINE, &[(self.title, "title")])?));
        Operation::varying(&[("lines", Parameter::List(fields))], Primitive::Start, vec![Step::each("lines", vec![start])?], &[])
    }

    /// An operation that states `note` on the order it is handed, and takes back its title when the optional `old` is given.
    fn noting(&self) -> Result<Operation, Refusal> {
        let steps = vec![always(Bound::state("on", &[(self.note, "note")]))?, when("old", Bound::retract("on", &[(self.title, "old")]))?];
        Operation::varying(&[("on", Parameter::Required(order())), ("note", Parameter::Required(text())), ("old", Parameter::Optional(text()))], Primitive::State, steps, &[])
    }

    /// An operation that calls `callee`, whose one parameter is `title`, with its own.
    fn passing(callee: &str) -> Result<Operation, Refusal> {
        let steps = vec![Step::Once(Once::Always(calls(callee, &[("title", "title")])?))];
        Operation::varying(&[("title", Parameter::Required(text()))], Primitive::Start, steps, &[])
    }

    /// An operation that starts one line stating its one parameter `title`.
    fn starting(&self) -> Result<Operation, Refusal> {
        Operation::declared(&[("title", text())], Primitive::Start, vec![Bound::start("made", LINE, &[(self.title, "title")])?], &[])
    }
}

/// `count` items that each give a title.
fn titled(count: usize) -> Result<Vec<Item>, Refusal> {
    (0..count).map(|each| Ok(Item::of(&[("title", word(&format!("line {each}"))?)], &[]))).collect()
}

/// The titles the parts of `flat` start lines with, in order.
fn titles(flat: &Flat) -> Vec<FactValue> {
    flat.parts()
        .iter()
        .filter_map(|part| match part {
            Part::Start { facts, .. } => facts.first().map(|(_attribute, value)| value.clone()),
            Part::Join { .. } | Part::Path { .. } | Part::State { .. } | Part::Retract { .. } | Part::Leave { .. } => None,
        })
        .collect()
}

#[test]
fn correct_an_each_runs_its_steps_once_an_item_in_the_order_of_the_list_and_never_for_an_empty_one() -> Result<(), Failure> {
    let held = Held::of(vec![("order lines", Names::new().lines()?)]);
    for count in [0, 1, 2, 7] {
        let flat = held.call("order lines", &Arguments::of(&[], &[]).listing("lines", titled(count)?))?;
        let want = (0..count).map(|each| word(&format!("line {each}"))).collect::<Result<Vec<_>, _>>()?;
        if flat.parts().len() != count || titles(&flat) != want {
            return Err(Failure::unequal("the parts of the items", &(count, want), &flat.parts()));
        }
    }
    refused(held.call("order lines", &Arguments::of(&[], &[])), &Refusal::ArgumentMissing, "JG1226", "no list given")
}

#[test]
fn isolated_a_unit_one_item_makes_is_named_by_that_items_steps_alone() -> Result<(), Failure> {
    let names = Names::new();
    let fields = BTreeMap::from([(String::from("title"), text())]);
    let steps = vec![
        Once::Always(Action::Primitive(Bound::start("made", LINE, &[(names.title, "title")])?)),
        Once::Always(Action::Primitive(Bound::join("group", "made", &[], &[(names.note, "title")])?)),
    ];
    let parameters = [("lines", Parameter::List(fields))];
    let grouped = Operation::varying(&parameters, Primitive::Start, vec![Step::each("lines", steps.clone())?], &[])?;
    let flat = Held::of(vec![("grouped", grouped)]).call("grouped", &Arguments::of(&[], &[]).listing("lines", titled(2)?))?;
    let mut made = Vec::new();
    let mut joined = Vec::new();
    for part in flat.parts() {
        match part {
            Part::Start { scope, unit, .. } => made.push(vec![Place::Made { scope: *scope, name: unit.clone() }]),
            Part::Join { members, .. } => joined.push(members.clone()),
            Part::Path { .. } | Part::State { .. } | Part::Retract { .. } | Part::Leave { .. } => return Err(Failure::unequal("a part", "a start or a join", part)),
        }
    }
    if made != joined || made.first() == made.last() {
        return Err(Failure::unequal("each item's node holds its own unit, no two the same", &made, &joined));
    }
    let after = vec![Step::each("lines", steps)?, always(Bound::join("group", "made", &[], &[(names.note, "state")]))?];
    let outside = Operation::varying(&[("lines", Parameter::List(BTreeMap::from([(String::from("title"), text())]))), ("state", Parameter::Required(text()))], Primitive::Start, after, &[]);
    refused(outside, &Refusal::UnitUnknown, "JG1281", "a step after the each names a unit of an item")
}

#[test]
fn correct_a_guarded_step_runs_only_when_its_optional_parameter_is_given_whatever_its_value() -> Result<(), Failure> {
    let held = Held::of(vec![("note", Names::new().noting()?)]);
    let on = [("on", id::issue())];
    let absent = held.call("note", &Arguments::of(&[("note", word("a note")?)], &on))?;
    let present = held.call("note", &Arguments::of(&[("note", word("a note")?), ("old", word("a title")?)], &on))?;
    let blank = held.call("note", &Arguments::of(&[("note", word("a note")?), ("old", word("")?)], &on))?;
    let primitives = |flat: &Flat| flat.parts().iter().map(Part::primitive).collect::<Vec<_>>();
    let (one, both) = (vec![Primitive::State], vec![Primitive::State, Primitive::Retract]);
    let got = (primitives(&absent), primitives(&present), primitives(&blank));
    let want = (one, both.clone(), both);
    if got != want {
        return Err(Failure::unequal("the step runs by presence alone: absent, present and empty", &want, &got));
    }
    refused(held.call("note", &Arguments::of(&[("note", word("a note")?), ("old", FactValue::number(1))], &on)), &Refusal::ArgumentTypeWrong, "JG1228", "an optional argument of another type")
}

#[test]
fn enforced_an_optional_parameter_read_outside_its_guard_is_refused_at_declaration_jg1358() -> Result<(), Failure> {
    let names = Names::new();
    let parameters = [("on", Parameter::Required(order())), ("old", Parameter::Optional(text())), ("other", Parameter::Optional(text()))];
    let state = |parameter: &str| Bound::state("on", &[(names.note, parameter)]);
    let declared = |steps: Vec<Step>| Operation::varying(&parameters, Primitive::State, steps, &[]);
    let _good = declared(vec![when("old", state("old"))?, when("other", state("other"))?])?;
    refused(declared(vec![always(state("old"))?, when("other", state("other"))?]), &Refusal::OptionalOutsideGuard, "JG1358", "read with no guard")?;
    refused(declared(vec![when("other", state("old"))?, when("other", state("other"))?]), &Refusal::OptionalOutsideGuard, "JG1358", "read under another guard")?;
    let made = [("title", Parameter::Optional(text())), ("state", Parameter::Required(text()))];
    let start = || when("title", Bound::start("made", LINE, &[(names.title, "title")]));
    let join = || Bound::join("group", "made", &[], &[(names.note, "state")]);
    let _good = Operation::varying(&made, Primitive::Start, vec![start()?, when("title", join())?], &[])?;
    refused(Operation::varying(&made, Primitive::Start, vec![start()?, always(join())?], &[]), &Refusal::OptionalOutsideGuard, "JG1358", "a unit made under a guard named outside it")
}

#[test]
fn enforced_a_guard_names_an_optional_parameter_and_an_each_a_list() -> Result<(), Failure> {
    let names = Names::new();
    let state = || Bound::state("on", &[(names.note, "note")]);
    let parameters = [("on", Parameter::Required(order())), ("note", Parameter::Required(text()))];
    let declared = |step: Step| Operation::varying(&parameters, Primitive::State, vec![step], &[]);
    let _good = declared(always(state())?)?;
    refused(declared(when("note", state())?), &Refusal::GuardNotOptional, "JG1360", "a guard on a required parameter")?;
    refused(declared(when("nothing", state())?), &Refusal::ParameterUnknown, "JG1221", "a guard on a parameter not declared")?;
    let each = |list: &str| -> Result<Step, Refusal> { Step::each(list, vec![Once::Always(Action::Primitive(state()?))]) };
    refused(declared(each("note")?), &Refusal::EachNotOverList, "JG1361", "an each over one value")?;
    refused(declared(each("nothing")?), &Refusal::ParameterUnknown, "JG1221", "an each over a parameter not declared")?;
    refused(declared(Step::each("note", Vec::new())?), &Refusal::EachNotOverList, "JG1361", "an empty each over one value")?;
    let empty = Operation::varying(&[("lines", Parameter::List(BTreeMap::new()))], Primitive::Start, vec![each("lines")?], &[]);
    refused(empty, &Refusal::ListWithoutField, "JG1362", "a list with no field")
}

#[test]
fn enforced_every_argument_is_declared_given_once_and_of_its_type_and_every_item_is_whole() -> Result<(), Failure> {
    let names = Names::new();
    let held = Held::of(vec![("order lines", names.lines()?), ("note", names.noting()?)]);
    let on = [("on", id::issue())];
    let note = word("a note")?;
    refused(held.call("note", &Arguments::of(&[], &on)), &Refusal::ArgumentMissing, "JG1226", "a required parameter not given")?;
    refused(held.call("note", &Arguments::of(&[("note", note.clone()), ("extra", note.clone())], &on)), &Refusal::ArgumentUnknown, "JG1227", "a parameter not declared")?;
    refused(held.call("note", &Arguments::of(&[("note", note.clone())], &on).listing("old", Vec::new())), &Refusal::ArgumentUnknown, "JG1227", "a list for one value")?;
    let listing = |item: Item| Arguments::of(&[], &[]).listing("lines", vec![Item::of(&[("title", note.clone())], &[]), item]);
    let _good = held.call("order lines", &listing(Item::of(&[("title", note.clone())], &[])))?;
    for (item, what) in [
        (Item::of(&[], &[]), "a field not given"),
        (Item::of(&[("title", FactValue::number(1))], &[]), "a field of another type"),
        (Item::of(&[("title", note.clone()), ("extra", note.clone())], &[]), "a field not declared"),
        (Item::of(&[("title", note.clone()), ("title", note.clone())], &[]), "a field given twice"),
        (Item::of(&[], &[("title", id::issue())]), "a unit for a fact field"),
    ] {
        refused(held.call("order lines", &listing(item)), &Refusal::ItemTypeWrong, "JG1359", what)?;
    }
    Ok(())
}

#[test]
fn correct_a_nested_call_flattens_where_its_step_stands_with_its_arguments_mapped() -> Result<(), Failure> {
    let names = Names::new();
    let fields = BTreeMap::from([(String::from("line title"), text())]);
    let nested = Once::Always(calls("start line", &[("title", "line title")])?);
    let steps = vec![always(Bound::state("on", &[(names.note, "note")]))?, Step::each("lines", vec![nested])?, Step::Once(Once::when("last", calls("start line", &[("title", "last")])?)?)];
    let parameters = [("on", Parameter::Required(order())), ("note", Parameter::Required(text())), ("lines", Parameter::List(fields)), ("last", Parameter::Optional(text()))];
    let ordering = Operation::varying(&parameters, Primitive::State, steps, &[])?;
    let held = Held::of(vec![("start line", names.starting()?), ("order", ordering)]);
    let items = vec![Item::of(&[("line title", word("one")?)], &[]), Item::of(&[("line title", word("two")?)], &[])];
    let on = [("on", id::issue())];
    let flat = held.call("order", &Arguments::of(&[("note", word("a note")?), ("last", word("three")?)], &on).listing("lines", items.clone()))?;
    let primitives: Vec<Primitive> = flat.parts().iter().map(Part::primitive).collect();
    if primitives != vec![Primitive::State, Primitive::Start, Primitive::Start, Primitive::Start] || titles(&flat) != vec![word("one")?, word("two")?, word("three")?] {
        return Err(Failure::unequal("the nested parts stand where their steps do", "one state, then a start for each title", &flat.parts()));
    }
    if flat.nested() != &BTreeSet::from([String::from("start line")]) {
        return Err(Failure::unequal("the kinds reached", "start line", flat.nested()));
    }
    let none = held.call("order", &Arguments::of(&[("note", word("a note")?)], &on).listing("lines", Vec::new()))?;
    if none.nested().is_empty() && none.parts().len() == 1 { Ok(()) } else { Err(Failure::unequal("no item and no last title", "one part and no kind reached", &none)) }
}

#[test]
fn enforced_a_nested_call_gives_the_called_kind_what_it_takes_or_is_refused_at_declaration() -> Result<(), Failure> {
    let names = Names::new();
    let chained = |parameter: Parameter, guard: bool, arguments: &[(&str, &str)]| -> Result<Result<(), Refusal>, Refusal> {
        let call = calls("start line", arguments)?;
        let once = if guard { Once::when("title", call)? } else { Once::Always(call) };
        // The step beside the call reads the parameter, so a call that leaves it out is refused for that and not for an unused one.
        let own = Bound::start("own", LINE, &[(names.title, "title")]);
        let own = if guard || matches!(parameter, Parameter::Optional(_)) { when("title", own)? } else { always(own)? };
        let outer = Operation::varying(&[("title", parameter)], Primitive::Start, vec![own, Step::Once(once)], &[])?;
        let held = Held::of(vec![("start line", names.starting()?), ("outer", outer)]);
        Ok(held.chain("outer").map(|_chain| ()))
    };
    chained(Parameter::Required(text()), false, &[("title", "title")])??;
    chained(Parameter::Optional(text()), true, &[("title", "title")])??;
    refused(chained(Parameter::Optional(text()), false, &[("title", "title")])?, &Refusal::OptionalOutsideGuard, "JG1358", "an optional parameter given unguarded to a required one")?;
    refused(chained(Parameter::Required(text()), false, &[])?, &Refusal::ArgumentMissing, "JG1226", "a required parameter not given")?;
    refused(chained(Parameter::Required(text()), false, &[("title", "title"), ("extra", "title")])?, &Refusal::ArgumentUnknown, "JG1227", "a parameter the called kind does not declare")?;
    refused(chained(Parameter::Required(ParameterType::Fact(FactType::Number)), false, &[("title", "title")])?, &Refusal::ArgumentTypeWrong, "JG1228", "another type")?;
    refused(Held::of(vec![("outer", Names::passing("start line")?)]).chain("outer"), &Refusal::CalledNotHeld, "JG1355", "a kind not held")
}

#[test]
fn enforced_a_cycle_of_any_length_is_refused_jg1356() -> Result<(), Failure> {
    let names = Names::new();
    let itself = Held::of(vec![("a", Names::passing("a")?)]);
    refused(itself.chain("a"), &Refusal::CallCycle, "JG1356", "a kind that calls itself")?;
    let three = Held::of(vec![("a", Names::passing("b")?), ("b", Names::passing("c")?), ("c", Names::passing("a")?)]);
    refused(three.chain("a"), &Refusal::CallCycle, "JG1356", "three kinds in a ring")?;
    let above = Held::of(vec![("top", Names::passing("a")?), ("a", Names::passing("b")?), ("b", Names::passing("a")?)]);
    refused(above.chain("top"), &Refusal::CallCycle, "JG1356", "a kind above a ring")?;
    // Two steps that call one kind are no cycle.
    let twice = vec![Step::Once(Once::Always(calls("start line", &[("title", "title")])?)), Step::Once(Once::Always(calls("start line", &[("title", "title")])?))];
    let twice = Operation::varying(&[("title", Parameter::Required(text()))], Primitive::Start, twice, &[])?;
    let held = Held::of(vec![("start line", names.starting()?), ("twice", twice)]);
    let flat = held.call("twice", &Arguments::of(&[("title", word("a title")?)], &[]))?;
    if flat.parts().len() == 2 { Ok(()) } else { Err(Failure::unequal("a kind called twice", "two parts", &flat.parts())) }
}

/// A ring of `calls` kinds one below another, the last starting a line: `kind 0` is the top.
fn ladder(names: &Names, calls: usize) -> Result<Held, Failure> {
    let mut kinds = BTreeMap::new();
    for each in 0..calls {
        let below = each.checked_add(1).ok_or_else(|| Failure::overflow("a depth"))?;
        let _above = kinds.insert(format!("kind {each}"), Names::passing(&format!("kind {below}"))?);
    }
    let _last = kinds.insert(format!("kind {calls}"), names.starting()?);
    Ok(Held(kinds))
}

#[test]
fn enforced_a_chain_of_the_depth_limit_is_taken_and_one_deeper_is_refused_jg1357() -> Result<(), Failure> {
    let names = Names::new();
    let flat = ladder(&names, DEPTH)?.call("kind 0", &Arguments::of(&[("title", word("deep")?)], &[]))?;
    if titles(&flat) != vec![word("deep")?] || flat.nested().len() != DEPTH {
        return Err(Failure::unequal("a chain of the depth limit: its title and the kinds it reaches", &("deep", DEPTH), &flat));
    }
    let deeper = DEPTH.checked_add(1).ok_or_else(|| Failure::overflow("a depth"))?;
    refused(ladder(&names, deeper)?.chain("kind 0").map(|_chain| ()), &Refusal::CallDepthOver, "JG1357", "one call deeper")
}

/// An operation whose `each` over `lines` runs `step`, which reads the item's `title`, `amount` and `unit`, as `uses` says it does.
fn repeated(fields: &[(&str, ParameterType)], shared: &[(&str, Parameter)], grant: Primitive, step: Bound) -> Result<Operation, Refusal> {
    let fields = fields.iter().map(|(name, typed)| ((*name).to_owned(), typed.clone())).collect();
    let mut parameters: Vec<(&str, Parameter)> = shared.to_vec();
    parameters.push(("lines", Parameter::List(fields)));
    let each = Step::each("lines", vec![Once::Always(Action::Primitive(step))])?;
    Operation::varying(&parameters, grant, vec![each], &[])
}

#[test]
fn enforced_each_count_at_the_acts_ceiling_is_expanded_and_one_over_it_refused_whole_with_the_acts_code() -> Result<(), Failure> {
    let names = Names::new();
    let line = || ParameterType::Unit(String::from(LINE));
    let amount = ParameterType::Fact(FactType::Amount);
    let title = Item::of(&[("title", word("a title")?)], &[]);
    let paid = Item::of(&[("amount", FactValue::amount(1)?)], &[("unit", id::issue())]);
    let member = Item::of(&[], &[("unit", id::issue())]);
    let (starts, facts) = (Bound::start("made", LINE, &[])?, Bound::state("on", &[(names.title, "title")])?);
    let paths = Bound::path(id::issue(), "amount", "on", "unit")?;
    let joins = Bound::join("group", "unit", &["on"], &[(names.note, "state")])?;
    let on = ("on", Parameter::Required(order()));
    // A start states nothing here, so its list is read by a second step: the unit field joins nothing and the titles are the facts.
    let started = {
        let steps = vec![Once::Always(Action::Primitive(starts)), Once::when("title", Action::Primitive(facts.clone()))?];
        let parameters = [on.clone(), ("title", Parameter::Optional(text())), ("lines", Parameter::List(BTreeMap::from([(String::from("unit"), line())])))];
        let leaving = Once::when("title", Action::Primitive(Bound::state("unit", &[(names.title, "title")])?))?;
        Operation::varying(&parameters, Primitive::Start, vec![Step::each("lines", [steps, vec![leaving]].concat())?], &[])?
    };
    let kinds = Held::of(vec![
        ("starts", started),
        ("facts", repeated(&[("title", text())], std::slice::from_ref(&on), Primitive::State, facts)?),
        ("paths", repeated(&[("amount", amount), ("unit", line())], std::slice::from_ref(&on), Primitive::Move, paths)?),
        ("memberships", repeated(&[("unit", line())], &[on, ("state", Parameter::Required(text()))], Primitive::Join, joins)?),
    ]);
    let given = [("on", id::issue())];
    for (name, item, own, most, want, code) in [
        ("starts", &member, Vec::new(), 500, TransactionRefusal::StartsOverCeiling, "JG522"),
        ("facts", &title, Vec::new(), 500, TransactionRefusal::FactsOverCeiling, TransactionRefusal::FactsOverCeiling.code()),
        ("paths", &paid, Vec::new(), 200, TransactionRefusal::PathsOverCeiling, TransactionRefusal::PathsOverCeiling.code()),
        // Each node takes two members, so 100 items are the 200 memberships of one act.
        ("memberships", &member, vec![("state", word("open")?)], 100, TransactionRefusal::MembershipsOverCeiling, TransactionRefusal::MembershipsOverCeiling.code()),
    ] {
        let listing = |count: usize| Arguments::of(&own, &given).listing("lines", vec![item.clone(); count]);
        let whole = kinds.call(name, &listing(most)).map_err(|refusal| Failure::from(refusal).within(&(name, most)))?;
        if whole.parts().len() != most {
            return Err(Failure::unequal("the parts the items made", &most, &whole.parts().len()).within(name));
        }
        let over = most.checked_add(1).ok_or_else(|| Failure::overflow("one past a ceiling"))?;
        refused(kinds.call(name, &listing(over)).map(|_flat| ()), &Refusal::Transaction(want), code, name)?;
    }
    Ok(())
}

#[test]
fn enforced_a_chain_no_act_could_carry_is_refused_at_declaration_however_its_steps_are_shared() -> Result<(), Failure> {
    let names = Names::new();
    // Each kind calls the one below it ten times, so three levels below the last make 1,000 starts from 10 steps a kind.
    let tenfold = |callee: &str| -> Result<Operation, Refusal> {
        let steps = (0_i32..10_i32).map(|_each| Ok(Step::Once(Once::Always(calls(callee, &[("title", "title")])?)))).collect::<Result<Vec<_>, Refusal>>()?;
        Operation::varying(&[("title", Parameter::Required(text()))], Primitive::Start, steps, &[])
    };
    let held = Held::of(vec![("one", names.starting()?), ("ten", tenfold("one")?), ("hundred", tenfold("ten")?), ("thousand", tenfold("hundred")?)]);
    let hundred = held.call("hundred", &Arguments::of(&[("title", word("a title")?)], &[]))?;
    if hundred.parts().len() != 100 {
        return Err(Failure::unequal("the starts that fit one act", &100, &hundred.parts().len()));
    }
    refused(held.chain("thousand").map(|_chain| ()), &Refusal::Transaction(TransactionRefusal::FactsOverCeiling), TransactionRefusal::FactsOverCeiling.code(), "1,000 starts of one fact each")
}

#[test]
fn enforced_the_grants_of_a_call_are_every_primitive_it_runs_and_every_kind_it_reaches_and_a_fixed_kind_keeps_its_one() -> Result<(), Failure> {
    let names = Names::new();
    let on = [("on", id::issue())];
    // A kind of fixed steps that calls Start and Join needs its own grant alone, as before.
    let fixed = Operation::declared(&[("title", text())], Primitive::Start, vec![Bound::start("made", LINE, &[(names.title, "title")])?, Bound::join("group", "made", &[], &[(names.note, "title")])?], &[])?;
    // It is named under Join here, whose grant no primitive of the call below it stands in for.
    let joining = Operation::declared(&[("title", text())], Primitive::Join, vec![Bound::start("made", LINE, &[(names.title, "title")])?, Bound::join("group", "made", &[], &[(names.note, "title")])?], &[])?;
    let outer = {
        let steps = vec![always(Bound::state("on", &[(names.note, "note")]))?, Step::Once(Once::when("title", calls("joining", &[("title", "title")])?)?)];
        Operation::varying(&[("on", Parameter::Required(order())), ("note", Parameter::Required(text())), ("title", Parameter::Optional(text()))], Primitive::State, steps, &[])?
    };
    let held = Held::of(vec![("fixed", fixed), ("joining", joining), ("outer", outer), ("note", names.noting()?)]);
    let (title, note) = (("title", word("a title")?), ("note", word("a note")?));
    let grants = |name: &str, facts: &[(&str, FactValue)], units: &[(&str, Uuid)]| held.call(name, &Arguments::of(facts, units)).map(|flat| flat.grants().clone());
    let got = [
        grants("fixed", std::slice::from_ref(&title), &[])?,
        grants("outer", std::slice::from_ref(&note), &on)?,
        grants("outer", &[note.clone(), title], &on)?,
        grants("note", &[note.clone(), ("old", word("a title")?)], &on)?,
    ];
    let want = [
        BTreeSet::from([Primitive::Start]),
        BTreeSet::from([Primitive::State]),
        BTreeSet::from([Primitive::State, Primitive::Start, Primitive::Join]),
        BTreeSet::from([Primitive::State, Primitive::Retract]),
    ];
    if got == want { Ok(()) } else { Err(Failure::unequal("the grants of each call", &want, &got)) }
}

#[test]
fn deterministic_a_kind_reads_back_from_its_bytes_whole_and_the_same_call_makes_the_same_parts() -> Result<(), Failure> {
    let names = Names::new();
    let fields = BTreeMap::from([(String::from("line title"), text()), (String::from("of"), order())]);
    let each = vec![Once::Always(calls("start line", &[("title", "line title")])?), Once::when("old", Action::Primitive(Bound::retract("of", &[(names.title, "old")])?))?, Once::Always(Action::Primitive(Bound::state("of", &[(names.note, "line title")])?))];
    let parameters = [("lines", Parameter::List(fields)), ("old", Parameter::Optional(text())), ("to", Parameter::Optional(order()))];
    let steps = vec![Step::each("lines", each)?, Step::Once(Once::when("to", Action::Primitive(Bound::join("group", "to", &[], &[(names.note, "state")])?))?)];
    let whole = Operation::varying(&[parameters.to_vec(), vec![("state", Parameter::Required(text()))]].concat(), Primitive::State, steps, &[(names.note, Sensitivity::Sensitive)])?;
    let (_shelf, version) = Shelf::<Operation>::of(id::issue()).declared("whole", whole.clone())?;
    let (bytes, class) = (version.encoded(), version.class().number());
    let back = Stored::of(class, "whole", 1, &bytes)?;
    let stored = Stored::Operation(version);
    if back != stored {
        return Err(Failure::unequal("the kind read back from its bytes", &stored, &back));
    }
    let short = bytes.split_last().map(|(_last, rest)| rest.to_vec()).ok_or_else(|| Failure::missing("last byte", &bytes))?;
    if Stored::of(class, "whole", 1, &short).is_ok() {
        return Err(Failure::unequal("a body cut short", "a refusal", "a kind"));
    }
    let held = Held::of(vec![("start line", names.starting()?), ("whole", whole)]);
    let item = Item::of(&[("line title", word("one")?)], &[("of", id::issue())]);
    let arguments = Arguments::of(&[("old", word("was")?), ("state", word("open")?)], &[("to", id::issue())]).listing("lines", vec![item.clone(), item]);
    let (first, again) = (held.call("whole", &arguments)?, held.call("whole", &arguments)?);
    if first == again && first.parts().len() == 7 { Ok(()) } else { Err(Failure::unequal("the same call twice, of seven parts", &first, &again)) }
}

#[test]
fn compatible_a_kind_of_fixed_steps_has_the_same_bytes_through_either_door_and_no_trailer() -> Result<(), Failure> {
    let names = Names::new();
    let fixed = names.starting()?;
    let same = Operation::varying(&[("title", Parameter::Required(text()))], Primitive::Start, vec![always(Bound::start("made", LINE, &[(names.title, "title")]))?], &[])?;
    if fixed != same || !fixed.fixed() || names.lines()?.fixed() || names.noting()?.fixed() || Names::passing("one")?.fixed() {
        return Err(Failure::unequal("a kind of required parameters and unguarded primitives is the one kind that is fixed", &same, &fixed));
    }
    let (_shelf, version) = Shelf::<Operation>::of(id::issue()).declared("fixed", fixed)?;
    // The body as every kind was stored before ADR 0018, written here by hand: one fact parameter, no unit parameter, the grant, one
    // Start step (1) with its unit, kind and fact, no attribute and no time guard, and nothing after them.
    let mut want: Vec<u8> = Vec::new();
    let number = |want: &mut Vec<u8>, value: i64| want.extend_from_slice(&value.to_be_bytes());
    let name = |want: &mut Vec<u8>, value: &str| -> Result<(), Failure> {
        want.extend_from_slice(&i64::try_from(value.len())?.to_be_bytes());
        want.extend_from_slice(value.as_bytes());
        Ok(())
    };
    number(&mut want, 1);
    name(&mut want, "title")?;
    number(&mut want, FactType::Text.number());
    number(&mut want, 0);
    number(&mut want, Primitive::Start.number());
    number(&mut want, 1);
    number(&mut want, 1);
    name(&mut want, "made")?;
    name(&mut want, LINE)?;
    number(&mut want, 1);
    want.extend_from_slice(names.title.as_bytes());
    name(&mut want, "title")?;
    number(&mut want, 0);
    number(&mut want, 0);
    if version.encoded() == want { Ok(()) } else { Err(Failure::unequal("a fixed kind's bytes", &want, &version.encoded())) }
}

#[test]
fn private_a_value_is_followed_through_lists_and_nested_calls_to_the_attribute_it_is_stated_under() -> Result<(), Failure> {
    let names = Names::new();
    let fields = BTreeMap::from([(String::from("line title"), text())]);
    let steps = vec![Step::each("lines", vec![Once::Always(calls("start line", &[("title", "line title")])?)])?, always(Bound::state("on", &[(names.note, "note")]))?];
    let parameters = [("lines", Parameter::List(fields)), ("on", Parameter::Required(order())), ("note", Parameter::Required(text()))];
    let outer = Operation::varying(&parameters, Primitive::State, steps, &[])?;
    let held = Held::of(vec![("start line", names.starting()?), ("outer", outer)]);
    let stated = held.chain("outer").and_then(|chain| chain.stated())?;
    let want = BTreeMap::from([(Source::Argument("note"), BTreeSet::from([names.note])), (Source::Field { list: "lines", field: "line title" }, BTreeSet::from([names.title]))]);
    if stated == want { Ok(()) } else { Err(Failure::unequal("the attributes each value is stated under", &want, &stated)) }
}
