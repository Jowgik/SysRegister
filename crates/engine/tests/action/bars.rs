//! The action unit against the bars that need no database (founder-rulings.md#trigger-and-action; design.md 4.2: one operation
//! is one act): one act of message passing, written once; an approval is a fact of the node. Each check asserts the exact
//! refusal code beside a good case. No check is changed to pass. Option D (founder-rulings.md#atoms-and-units): an act takes its
//! trigger and its transaction as the units themselves and issues its node's and action's ids, so each act here begins from a
//! proven trigger and its transaction; what a caller can still order is the transactions.

mod common;
#[path = "../record/opened.rs"]
mod opened;

use support::NetsOf as _;
use store::stored::Reads;
use record::line::Lines;
use base::id as measure;
use record::start::Start;
use record::state::{Last, VersionRow};
use record::value::{Permit, Sides};
use action::act::Entry;
use action::node::Row as ActNodeRow;
use store::action::node::Column as ActNodeColumn;
use action::node::Used;
use action::Row as StoredAction;
use store::action::{Column, Constraint};
use action::operation::{Called, Level, Operation};
use action::refusal::Refusal;
use common::{Loose, Row};
use node::member::Member;
use sea_query::PostgresQueryBuilder;
use engine::cause::Cause;
use record::path::Move;
use transaction::refusal::Refusal as TransactionRefusal;
use trigger::Proven;
use base::id::{self, Uuid};
use std::collections::BTreeMap;

use store::stored::{Cell, Kind};
use action::act::Act;
use engine::declaration::fact::CheckedFact;
use transaction::Transaction;
pub(crate) use fixture::shared::{at};
use support::row::{good, want_coded};


fn good_tx(got: Result<Transaction<engine::cause::Cause, base::mark::Lent>, TransactionRefusal>) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, String> {
    got.map_err(|r| format!("a transaction refused: {r:?}"))
}

/// How an act of these checks enters: the gate held the grant (the gate's own checks are the grant unit's).
fn entry(called: Called<engine::cause::Cause>) -> Result<Entry<engine::cause::Cause>, String> {
    let _operation = match called.clone() {
        Called::One(operation) => operation,
        Called::Many(operations) => match operations.first() {
            Some(operation) => operation.clone(),
            None => Operation::Start,
        },
        Called::NoSingleOne | Called::Unheld(_) => Operation::Start,
    };
    Ok(Entry::new(called.clone(), Level::Unit, Used::of(id::issue()), record::start::Under::of("Trigger", 1).map_err(|r| format!("{r:?}"))?, record::start::Under::of("Operation", 1).map_err(|r| format!("{r:?}"))?))
}

/// The version a transaction makes of a unit it starts: the unit's own change, as the record unit makes it.
fn version(wall: Uuid, unit: Uuid, tx: Uuid, at_micros: i64) -> Result<VersionRow, String> {
    let by = common::applied(&good("a proof", common::signed(wall, at_micros)?.proven())?, tx, at(at_micros)?, Vec::new())?;
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    let held = opened::holdings(by.header(), unit, sides.clone(), measure::issue(), &[1], &BTreeMap::new())?.map_err(|r| format!("holdings refused: {r:?}"))?;
    let started = { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[], &held) }
        .map_err(|r| format!("a start refused: {r:?}"))?;
    { let hd = (by.header()).clone(); VersionRow::following(&Last::Never, started.changes(), hd.wall(), hd.id(), hd.time()).map(|made| made.row()) }
        .map_err(|r| format!("a version refused: {r:?}"))
}

/// Every unit and id the acts here need, issued once so two builds can be compared: one proven trigger, the ids of six
/// transactions and six units.
struct Setup {
    wall: Uuid,
    signed: common::Signed,
    transactions: Vec<Uuid>,
    units: Vec<Uuid>,
    measure: Uuid,
}

impl Setup {
    fn new() -> Result<Self, String> {
        let wall = id::issue();
        Ok(Self {
            wall,
            signed: common::signed(wall, 5)?,
            transactions: (0..6).map(|_number| id::issue()).collect(),
            units: (0..6).map(|_number| id::issue()).collect(),
            measure: measure::issue(),
        })
    }

    /// The trigger, proven again for each act begun from it: a proven claim has one owner.
    fn trigger(&self) -> Result<Proven, String> {
        good("a proof", self.signed.proven())
    }

    fn unit(&self, index: usize) -> Result<Uuid, String> {
        self.units.get(index).copied().ok_or_else(|| format!("no unit {index}"))
    }

    fn transaction(&self, index: usize) -> Result<Uuid, String> {
        self.transactions.get(index).copied().ok_or_else(|| format!("no transaction {index}"))
    }

    /// The applied transaction of slot `slot` at `micros`, moving `moves`.
    fn applied(&self, slot: usize, micros: i64, moves: Vec<Move>) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, String> {
        common::applied(&self.trigger()?, self.transaction(slot)?, micros, moves)
    }

    /// The refused transaction of slot `slot` at `micros`.
    fn refused(&self, slot: usize, micros: i64, cause: Cause) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, String> {
        Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&self.trigger()?), self.transaction(slot)?, "an act", at(micros)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause, base::fact::Facts::None).map_err(|r| format!("{r:?}"))
    }

    /// The act over `first`, which calls the one operation `called`.
    fn begun(&self, first: Transaction<engine::cause::Cause, base::mark::Lent>, called: Called<engine::cause::Cause>) -> Result<Act<engine::cause::Cause, CheckedFact>, String> {
        good("the act", Act::<engine::cause::Cause, CheckedFact>::begin(self.trigger()?, Vec::new(), first, &[], base::fact::Facts::None, entry(called)?))
    }

    /// One path of `minor` from unit `from` to unit `to`: a transfer (design.md, section 5).
    fn pay(&self, from: usize, to: usize, minor: i64) -> Result<Vec<Move>, String> {
        let amount = base::amount::parse_minor(minor).map_err(|r| format!("an amount refused: {r:?}"))?;
        Ok(vec![Move::declared(self.measure, amount, self.unit(from)?, self.unit(to)?).map_err(|r| format!("a move refused: {r:?}"))?])
    }
}

fn leaf_of(act: &Act<engine::cause::Cause, CheckedFact>) -> [u8; 32] {
    act.action().leaf()
}

#[test]
fn correct_the_same_act_gives_the_same_leaf_and_another_transaction_gives_another() -> Result<(), String> {
    let setup = Setup::new()?;
    let one = setup.begun(setup.applied(0, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Move))?;
    let two = setup.begun(setup.applied(0, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Move))?;
    if leaf_of(&one) != leaf_of(&two) {
        return Err(String::from("the same input gave other leaves"));
    }
    let other = setup.begun(setup.applied(1, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Move))?;
    if leaf_of(&other) == leaf_of(&one) {
        return Err(String::from("another transaction gave the leaf of the first"));
    }
    let another_operation = setup.begun(setup.applied(0, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Start))?;
    // The operation an act called is recorded by its act node's own row (design.md section 3), not by the action's leaf.
    if another_operation.record().called() == one.record().called() || another_operation.record() == one.record() {
        return Err(String::from("another operation called gave the act node record of the first"));
    }
    let chained: Vec<[u8; 32]> = [&one, &two].iter().map(|act| act.changes().leaf()).collect::<Result<_, _>>().map_err(|r| format!("{r:?}"))?;
    if chained.first() != chained.get(1) {
        return Err(String::from("the membership changes of one act hashed differently twice"));
    }
    Ok(())
}

#[test]
fn correct_the_act_node_holds_its_trigger_its_action_and_its_transaction() -> Result<(), String> {
    let setup = Setup::new()?;
    let act = setup.begun(setup.applied(0, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Move))?;
    // The act node's members are derived from the act and written as no membership row (design.md section 3).
    let members = act.members().to_vec();
    let trigger = Member::Trigger(setup.trigger()?.id());
    let (mut triggers, mut actions, mut transactions) = (0_usize, 0_usize, 0_usize);
    for member in &members {
        match member {
            Member::Trigger(_) => triggers += 1,
            Member::Action(_) => actions += 1,
            Member::Transaction(_) => transactions += 1,
            Member::Record(_) | Member::Node(_) => {}
        }
    }
    let counts = (triggers, actions, transactions);
    if counts != (1, 1, 1) || !members.contains(&trigger) {
        return Err(format!("the node holds {counts:?} (triggers, actions, transactions): want one of each"));
    }
    if !act.changes().as_slice().is_empty() {
        return Err(String::from("the act node's members were written as membership rows"));
    }
    if act.paths().len() != 1 || !matches!(act.outcome(), transaction::outcome::Outcome::Applied) {
        return Err(String::from("the act lost its path"));
    }
    if act.record().called() != Called::One(Operation::Move) || act.record().level() != Level::Unit {
        return Err(String::from("the action does not record the operation the act called and the level it entered by"));
    }
    Ok(())
}

#[test]
fn correct_an_act_that_is_refused_by_a_check_is_made_by_the_checks_that_see_it() -> Result<(), String> {
    let setup = Setup::new()?;
    let one_sided = vec![Move::declared(setup.measure, base::amount::parse_minor(5).map_err(|r| format!("{r:?}"))?, setup.unit(0)?, setup.unit(1)?).map_err(|r| format!("a move refused: {r:?}"))?];
    // A single path is a transfer (design.md, section 5): it is applied, and it lowers the unit it leaves and raises the one it reaches.
    let transfer = good_tx(Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&setup.trigger()?), setup.transaction(1)?, "an act", at(20)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, transaction::changes::Changes::of(one_sided, base::fact::Facts::None, record::effect::Effect::Changes, transaction::changes::Asked::none()).map_err(|r| format!("{r:?}"))?))?;
    let nets = transfer.nets().map_err(|r| format!("nets refused: {r:?}"))?;
    if nets.of_unit(setup.unit(0)?) != [(setup.measure, -5)] || nets.of_unit(setup.unit(1)?) != [(setup.measure, 5)] {
        return Err(format!("a single path of 5 did not lower one unit and raise the other: {nets:?}"));
    }
    let (one, again) = (version(setup.wall, setup.unit(0)?, setup.transaction(1)?, 20)?, version(setup.wall, setup.unit(0)?, setup.transaction(1)?, 20)?);
    want_coded(
        "one membership twice",
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.applied(1, 20, Vec::new())?, &[one, again], base::fact::Facts::None, entry(Called::One(Operation::Start))?),
        Refusal::Node(node::refusal::Refusal::ChangeRepeated),
        "JG1010",
    )?;
    let strange = version(setup.wall, setup.unit(0)?, setup.transaction(2)?, 20)?;
    want_coded(
        "a version another transaction made",
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.applied(1, 20, Vec::new())?, &[strange], base::fact::Facts::None, entry(Called::One(Operation::Start))?),
        Refusal::VersionOfAnotherTransaction,
        "JG1112",
    )?;
    let foreign = version(id::issue(), setup.unit(0)?, setup.transaction(1)?, 20)?;
    want_coded(
        "a version of another wall",
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.applied(1, 20, Vec::new())?, &[foreign], base::fact::Facts::None, entry(Called::One(Operation::Start))?),
        Refusal::VersionOfAnotherWall,
        "JG1111",
    )?;
    let other = common::applied(&good("a proof", common::signed(setup.wall, 5)?.proven())?, setup.transaction(1)?, 20, Vec::new())?;
    want_coded(
        "a transaction of another trigger",
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), other, &[], base::fact::Facts::None, entry(Called::One(Operation::Start))?),
        Refusal::Transaction(TransactionRefusal::TriggerDisagrees),
        "JG508",
    )?;
    good("the same act with its own version", {
        let own = version(setup.wall, setup.unit(0)?, setup.transaction(1)?, 20)?;
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.applied(1, 20, Vec::new())?, &[own], base::fact::Facts::None, entry(Called::One(Operation::Start))?)
    })
    .map(|_act| ())
}

#[test]
fn correct_an_applied_act_must_hold_the_grant_it_used_and_only_a_refused_act_may_hold_none() -> Result<(), String> {
    let setup = Setup::new()?;
    let called = Called::One(Operation::Start);
    want_coded(
        "an applied act that used no grant",
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.applied(3, 20, Vec::new())?, &[], base::fact::Facts::None, Entry::new(called.clone(), Level::Unit, Used::Nothing, record::start::Under::of("Trigger", 1).map_err(|r| format!("{r:?}"))?, record::start::Under::of("Operation", 1).map_err(|r| format!("{r:?}"))?)),
        Refusal::AppliedWithoutGrant,
        "JG1116",
    )?;
    let _granted = good("an applied act that used a grant", Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.applied(3, 20, Vec::new())?, &[], base::fact::Facts::None, Entry::new(called.clone(), Level::Unit, Used::of(id::issue()), record::start::Under::of("Trigger", 1).map_err(|r| format!("{r:?}"))?, record::start::Under::of("Operation", 1).map_err(|r| format!("{r:?}"))?)))?;
    let withheld = setup.refused(4, 20, Cause::Transaction(TransactionRefusal::ReasonBlank))?;
    good("a refused act the gate withheld, which used no grant", Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), withheld, &[], base::fact::Facts::None, Entry::new(called.clone(), Level::Unit, Used::Nothing, record::start::Under::of("Trigger", 1).map_err(|r| format!("{r:?}"))?, record::start::Under::of("Operation", 1).map_err(|r| format!("{r:?}"))?)))
        .map(|_act| ())
}

#[test]
fn correct_a_refused_act_moves_and_reaches_nothing() -> Result<(), String> {
    let setup = Setup::new()?;
    let cause = Cause::Transaction(TransactionRefusal::ReasonBlank);
    let reaches = vec![version(setup.wall, setup.unit(0)?, setup.transaction(0)?, 10)?];
    want_coded(
        "a refused act reaching a unit",
        Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.refused(0, 10, cause.clone())?, &reaches, base::fact::Facts::None, entry(Called::NoSingleOne)?),
        Refusal::RefusedActReaches,
        "JG1103",
    )?;
    let begun = good("a refused act with nothing", Act::<engine::cause::Cause, CheckedFact>::begin(setup.trigger()?, Vec::new(), setup.refused(0, 10, cause)?, &[], base::fact::Facts::None, entry(Called::NoSingleOne)?))?;
    if !begun.paths().is_empty() || matches!(begun.outcome(), transaction::outcome::Outcome::Applied) {
        return Err(String::from("a refused act moved value or finished"));
    }
    if matches!(begun.record().called(), Called::One(_)) {
        return Err(String::from("an act that called no single operation records one"));
    }
    Ok(())
}

#[test]
fn correct_a_stored_action_is_held_to_its_leaf_and_the_act_node_to_its_operation_and_its_level() -> Result<(), String> {
    let setup = Setup::new()?;
    let act = setup.begun(setup.applied(0, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Move))?;
    let action = act.action();
    let facts: Vec<_> = action.facts().to_vec();
    let read = good("read back", StoredAction::<base::mark::Read>::read(&Row::<Loose>::of(&action.row())?))?;
    if good("assembled", read.clone().assemble(facts.clone()))? != action.kept() {
        return Err(String::from("a stored action differs from the one written"));
    }
    let mut tampered = Row::<Loose>::of(&action.row())?;
    tampered.set(&Column::Time, Cell::Time(at(11)?))?;
    want_coded("a time changed under its leaf", good("tampered", StoredAction::<base::mark::Read>::read(&tampered))?.assemble(facts.clone()), Refusal::ActionLeafMismatch, "JG1102")?;
    // The operation and the level are the act node's (design.md 4.2), read by the one table of numbers.
    let mut unknown = Row::<Loose>::of(act.record())?;
    unknown.set(&ActNodeColumn::Operation, Cell::Int(99))?;
    want_coded("an operation no number names", ActNodeRow::<engine::cause::Cause, base::mark::Read>::read(&unknown), Refusal::OperationUnknown, "JG1114")?;
    let mut lost_level = Row::<Loose>::of(act.record())?;
    lost_level.set(&ActNodeColumn::Level, Cell::Int(99))?;
    want_coded("a level no number names", ActNodeRow::<engine::cause::Cause, base::mark::Read>::read(&lost_level), Refusal::LevelUnknown, "JG1115")?;
    let mut two_ways = Row::<Loose>::of(act.record())?;
    two_ways.set(&ActNodeColumn::Unheld, Cell::Int(1))?;
    want_coded("a single operation and an unheld call at once", ActNodeRow::<engine::cause::Cause, base::mark::Read>::read(&two_ways), Refusal::CalledTwoWays, "JG1118")?;
    let mut single_ops = Vec::new();
    single_ops.extend_from_slice(&1_i64.to_be_bytes());
    single_ops.extend_from_slice(&1_usize.to_be_bytes());
    single_ops.extend_from_slice(&Operation::Move.number().to_be_bytes());
    let mut one_operation_set = Row::<Loose>::of(act.record())?;
    one_operation_set.set(&ActNodeColumn::Operation, Cell::Absent(Kind::Int))?;
    one_operation_set.set(&ActNodeColumn::Grant, Cell::Absent(Kind::Id))?;
    one_operation_set.set(&ActNodeColumn::UnheldPath, Cell::Bytes(single_ops))?;
    want_coded("a stored mixed set of one operation", ActNodeRow::<engine::cause::Cause, base::mark::Read>::read(&one_operation_set), Refusal::CalledOperationsMalformed, "JG1119")?;
    let grant = id::issue();
    let mut duplicate_grants = Vec::new();
    duplicate_grants.extend_from_slice(&2_i64.to_be_bytes());
    duplicate_grants.extend_from_slice(&2_usize.to_be_bytes());
    duplicate_grants.extend_from_slice(grant.as_bytes());
    duplicate_grants.extend_from_slice(grant.as_bytes());
    let mut repeated_grant = Row::<Loose>::of(act.record())?;
    repeated_grant.set(&ActNodeColumn::Grant, Cell::Absent(Kind::Id))?;
    repeated_grant.set(&ActNodeColumn::UnheldPath, Cell::Bytes(duplicate_grants))?;
    want_coded("a stored grant list that repeats a grant", ActNodeRow::<engine::cause::Cause, base::mark::Read>::read(&repeated_grant), Refusal::UsedMalformed, "JG1120")?;
    let table = <action::Row<base::mark::Read> as store::stored::Stored>::table().to_string(PostgresQueryBuilder);
    for need in [Constraint::OncePerNode, Constraint::Trigger, Constraint::Node] {
        let name = sea_query::Iden::to_string(&need);
        if !table.contains(&name) {
            return Err(format!("the actions table lacks {name}: {table}"));
        }
    }
    if table.contains("outcome") {
        return Err(String::from("the actions table holds an outcome: its home is the transaction"));
    }
    Ok(())
}

#[test]
fn correct_every_refusal_has_its_own_code_in_the_range() -> Result<(), String> {
    let mut seen = Vec::new();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../action/src/refusal.rs");
    for refusal in ban::table(&source, "Refusal", |code| base::code_number(code).map_err(|malformed| format!("{malformed:?}")).and_then(|number| Refusal::from_number(number).map_err(|refused| format!("{refused:?}"))), Refusal::code)? {
        let code = refusal.code();
        let digits = code.strip_prefix("JG").ok_or("no JG prefix")?;
        let number: i64 = digits.parse().map_err(|_bad| String::from("not a number"))?;
        if !(1100..1150).contains(&number) || seen.contains(&code) {
            return Err(format!("{refusal:?} has {code}, out of range or twice"));
        }
        seen.push(code);
    }
    Ok(())
}

/// The later version of the node `node_of`'s act began, made by the transaction `tx` of `wall` at time 20, stating one yes.
fn node_version(node_of: &Act<engine::cause::Cause, CheckedFact>, wall: Uuid, tx: Uuid) -> Result<node::State<CheckedFact>, String> {
    let declaration = engine::declaration::fact::FactDeclaration::parse(
        &id::issue().to_string(),
        &engine::declaration::fact::StatedLimits::yes_no(0, 1),
    )
    .map_err(|r| format!("a declaration refused: {r:?}"))?;
    let checked = declaration.check(&base::fact::FactValue::yes_no(true)).map_err(|r| format!("a fact refused: {r:?}"))?;
    let node = node_of.node();
    node::State::following(node.header(), &node.state().last(), wall, tx, at(20)?, vec![node::fact::Statement::assert(checked)])
        .map_err(|r| format!("a node version refused: {r:?}"))
}

/// Decided 2026-11-14b, C: a node whose facts an act changed is a member of the act's node once, its version of the act's
/// wall and transaction; each refusal beside the good case.
#[test]
fn connected_a_node_an_act_changes_is_of_its_wall_and_transaction_and_changed_once() -> Result<(), String> {
    let setup = Setup::new()?;
    let begun = setup.begun(setup.applied(0, 10, Vec::new())?, Called::One(Operation::Start))?;
    let linked = |changed: Vec<node::State<CheckedFact>>| node::link::Linked::none().changing(changed);
    let changing = |changed: Vec<node::State<CheckedFact>>| -> Result<Result<Act<engine::cause::Cause, CheckedFact>, Refusal>, String> {
        Ok(Act::begin_linking(setup.trigger()?, Vec::new(), setup.applied(1, 20, Vec::new())?, &[], base::fact::Facts::None, linked(changed), entry(Called::One(Operation::State))?))
    };
    let own = node_version(&begun, setup.wall, setup.transaction(1)?)?;
    let act = good("a node changed by the act's own transaction", changing(vec![own.clone()])?)?;
    if !act.members().contains(&Member::Node(begun.node().header().id())) {
        return Err(String::from("the node the act changed is not a member of the act's node"));
    }
    let other = Setup::new()?;
    let foreign = other.begun(other.applied(0, 10, Vec::new())?, Called::One(Operation::Start))?;
    want_coded("a node of another wall", changing(vec![node_version(&foreign, other.wall, setup.transaction(1)?)?])?, Refusal::VersionOfAnotherWall, "JG1111")?;
    want_coded("a node changed by another transaction", changing(vec![node_version(&begun, setup.wall, setup.transaction(2)?)?])?, Refusal::VersionOfAnotherTransaction, "JG1112")?;
    want_coded("one node changed twice", changing(vec![own.clone(), own])?, Refusal::Node(node::refusal::Refusal::ChangeRepeated), "JG1010")
}

/// Decided 2026-11-13b: "the previous hash, this transaction, what changed". An action holds its act's transaction, taken
/// by its act from the transaction itself, and its leaf covers it: the same row naming another transaction is refused.
#[test]
fn correct_an_action_holds_its_acts_transaction_under_its_leaf() -> Result<(), String> {
    let setup = Setup::new()?;
    let act = setup.begun(setup.applied(2, 10, setup.pay(0, 1, 5)?)?, Called::One(Operation::Move))?;
    let held = act.action().transaction();
    if held != setup.transaction(2)? || held != act.transaction().header().id() {
        return Err(String::from("the act does not hold its transaction"));
    }
    let facts: Vec<_> = act.action().facts().to_vec();
    let read = good("read back", StoredAction::<base::mark::Read>::read(&Row::<Loose>::of(&act.action().row())?))?;
    if read.transaction() != setup.transaction(2)? {
        return Err(String::from("a stored action lost its transaction"));
    }
    let mut moved = Row::<Loose>::of(&act.action().row())?;
    moved.set(&Column::Transaction, Cell::Id(setup.transaction(1)?))?;
    want_coded("a transaction changed under its leaf", good("moved", StoredAction::<base::mark::Read>::read(&moved))?.assemble(facts), Refusal::ActionLeafMismatch, "JG1102")?;
    let added = engine::schema::Step::ActionTransactions.statement().sql();
    if !added.contains("\"tx_id\" bytea NOT NULL") {
        return Err(format!("the step gives an action no not-null transaction column: {added}"));
    }
    if !<action::Row<base::mark::Read> as store::stored::Stored>::columns().contains(&Column::Transaction) {
        return Err(String::from("an action row does not write its transaction"));
    }
    Ok(())
}
