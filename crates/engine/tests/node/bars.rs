//! The node unit against the bars that need no database (founder-rulings.md#atoms-and-units, #trigger-and-action, #place).
//! Each check names its bar and asserts the exact refusal code beside a good case, so a refusal cannot pass for the wrong
//! reason. Graphs of any size and depth: 70,000 memberships at one node, one unit at 100 nodes, nodes nested 10 deep, a
//! loop among nodes. No check is changed to pass.

mod common;
#[path = "../record/opened.rs"]
mod opened;

use store::stored::Reads;
use base::text;
use record::version;
use common::{Loose, Row};
use engine::declaration::fact::{CheckedFact, FactDeclaration, StatedLimits};
use engine::declaration::Terms;
use engine::cause::Cause;
use base::fact::{FactType, FactValue};
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use action::act::Entry;
use action::node::Used;
use action::operation::{Called, Level, Operation};
use node::change::Change;
use node::change::{Changes, Step};
use base::codec::{Part, Put};
use node::link::{Asked, Beginning, Found};
use node::member::Atom;
use node::roster::Roster;
use store::node::change::Column as MembershipColumn;
use store::stored::Kind;
use std::collections::BTreeSet;
use node::fact::Ask;
use node::fact::{Decision, Statement};
use node::member::Member;
use node::{Current, FactRow, Header, Last, Node, State, VersionRow};
use store::node::{FactColumn, VersionColumn};
use node::refusal::Refusal;
use record::fact::Stance;
use record::line::Lines;
use base::id as measure;
use record::start::{Pinned, Start};
use record::state::{Last as RecordLast, VersionRow as RecordVersion};
use record::value::{Permit, Sides};
use action::refusal::Refusal as ActionRefusal;
use trigger::Proven;
use sea_query::PostgresQueryBuilder;
use base::id::{self, Uuid};
use std::collections::BTreeMap;
use store::stored::{Cell, Stored};
use base::time;
use action::act::Act;
use transaction::Transaction;
pub(crate) use fixture::shared::{at};
use support::row::{good, want_coded};


/// A declaration of a new attribute: its type, its range or length, and for text a format of every class.
fn declared(fact_type: FactType, low: i64, high: i64) -> Result<FactDeclaration, String> {
    let stated = if fact_type == FactType::Text { StatedLimits::text(low, high, engine::declaration::format::every()) } else { StatedLimits::spanned(fact_type, low, high).map_err(|r| format!("limits refused: {r:?}"))? };
    FactDeclaration::parse(&id::issue().to_string(), &stated).map_err(|r| format!("a declaration refused: {r:?}"))
}

fn checked(declaration: &FactDeclaration, value: FactValue) -> Result<CheckedFact, String> {
    declaration.check(&value).map_err(|r| format!("a fact refused: {r:?}"))
}

/// The one check a request's begun nodes' facts pass, against the declarations of `wall`, none here: what `Asked::admit`
/// takes to turn each ask into the checked fact a node states (the engine's `Terms::node_fact`).
fn checked_by(wall: Uuid) -> Result<impl Fn(&Ask) -> Result<CheckedFact, Cause>, String> {
    let terms = Terms::of(wall, Vec::new(), &std::collections::BTreeMap::new(), Vec::new(), &std::collections::BTreeMap::new()).map_err(|failure| format!("{failure:?}"))?;
    Ok(move |ask: &Ask| terms.node_fact(ask).map_err(Cause::of_declaration))
}

fn flag(value: bool) -> Result<CheckedFact, String> {
    checked(&declared(FactType::YesNo, 0, 1)?, FactValue::yes_no(value))
}

/// The node an act of `trigger` begins over the transaction `first`, stating `facts`: a node is begun only by its act
/// (option D), its id issued from the trigger.
fn begun_by(trigger: &common::Signed, first: Uuid, facts: Vec<CheckedFact>) -> Result<Node<CheckedFact>, ActionRefusal> {
    let trigger = trigger.proven()?;
    let transaction = Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&trigger), first, "an act", time::parse(10)?, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(Vec::new(), base::fact::Facts::None, record::effect::Effect::Changes, transaction::changes::Asked::none())?)?;
    Act::<engine::cause::Cause, CheckedFact>::begin(trigger, facts, transaction, &[], base::fact::Facts::None, entry(Called::One(Operation::Start))?).map(|act| act.node().clone())
}

/// How an act of these checks enters: the gate held the grant (the gate's own checks are the grant unit's).
fn entry(called: Called<engine::cause::Cause>) -> Result<Entry<engine::cause::Cause>, record::refusal::Refusal> {
    let _operation = match called.clone() {
        Called::One(operation) => operation,
        Called::Many(operations) => match operations.first() {
            Some(operation) => operation.clone(),
            None => Operation::Start,
        },
        Called::NoSingleOne | Called::Unheld(_) => Operation::Start,
    };
    Ok(Entry::new(called, Level::Unit, Used::of(id::issue()), record::start::Under::of("Trigger", 1)?, record::start::Under::of("Operation", 1)?))
}

/// The trigger `signed` proves, again for each act begun from it: a proven claim has one owner.
fn proven(signed: &common::Signed) -> Result<Proven, String> {
    signed.proven().map_err(|r| format!("a proof refused: {r:?} ({})", r.code()))
}

fn begin(wall: Uuid, facts: Vec<CheckedFact>) -> Result<Node<CheckedFact>, String> {
    begun_by(&common::signed(wall, 5)?, id::issue(), facts).map_err(|r| format!("a node: refused {r:?} ({})", r.code()))
}

/// The version a transaction makes of a unit it starts: the unit's own change, as the record unit makes it.
fn version(wall: Uuid, unit: Uuid, tx: Uuid) -> Result<RecordVersion, String> {
    let by = common::applied(&common::proven(wall, 20)?, tx, at(20)?)?;
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    let held = opened::holdings(by.header(), unit, sides.clone(), measure::issue(), &[1], &BTreeMap::new())?.map_err(|r| format!("holdings refused: {r:?}"))?;
    let started = { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[], &held) }
        .map_err(|r| format!("a start refused: {r:?}"))?;
    let header = by.header();
    RecordVersion::following(&RecordLast::Never, started.changes(), header.wall(), header.id(), header.time()).map(|made| made.row())
        .map_err(|r| format!("a version refused: {r:?}"))
}

/// The units an act is made of, made once so the same act can be made again: its trigger and its first transaction's id,
/// and the node and first action ids the act issues from that trigger (option D: no caller gives them).
struct Ids {
    wall: Uuid,
    trigger: common::Signed,
    transaction: Uuid,
    action: Uuid,
}

impl Ids {
    fn new(wall: Uuid) -> Result<Self, String> {
        let trigger = common::signed(wall, 10)?;
        let transaction = id::issue();
        let act = Act::<engine::cause::Cause, CheckedFact>::begin(proven(&trigger)?, Vec::new(), common::applied(&proven(&trigger)?, transaction, 20)?, &[], base::fact::Facts::None, entry(Called::One(Operation::Start)).map_err(|failure| format!("{failure:?}"))?)
            .map_err(|r| format!("an act refused: {r:?} ({})", r.code()))?;
        Ok(Self { wall, action: act.action().id(), trigger, transaction })
    }

    fn versions(wall: Uuid, transaction: Uuid, units: &[Uuid]) -> Result<Vec<RecordVersion>, String> {
        units.iter().map(|unit| version(wall, *unit, transaction)).collect()
    }

    /// The act, where its transaction changed `units`: the act derived its node's members from its trigger, its action, its
    /// transaction and the versions, and wrote no membership row for them (design.md section 3).
    fn begun(&self, units: &[Uuid]) -> Result<Act<engine::cause::Cause, CheckedFact>, String> {
        let versions = Self::versions(self.wall, self.transaction, units)?;
        Act::<engine::cause::Cause, CheckedFact>::begin(proven(&self.trigger)?, Vec::new(), common::applied(&proven(&self.trigger)?, self.transaction, 20)?, &versions, base::fact::Facts::None, entry(Called::One(Operation::Start)).map_err(|failure| format!("{failure:?}"))?)
            .map_err(|r| format!("an act refused: {r:?} ({})", r.code()))
    }
}

#[test]
fn correct_a_node_keeps_its_checked_facts_in_attribute_order_each_once() -> Result<(), String> {
    let wall = id::issue();
    let yes_no = declared(FactType::YesNo, 0, 1)?;
    let number = declared(FactType::Number, 0, 10)?;
    let (yes, seven) = (checked(&yes_no, FactValue::yes_no(true))?, checked(&number, FactValue::number(7))?);
    let mut order = vec![yes_no.attribute(), number.attribute()];
    order.sort();
    let (trigger, first) = (common::signed(wall, 5)?, id::issue());
    let node = begun_by(&trigger, first, vec![yes.clone(), seven.clone()]).map_err(|r| format!("a node refused: {r:?}"))?;
    if node.facts().into_iter().map(CheckedFact::attribute).collect::<Vec<Uuid>>() != order {
        return Err(String::from("the facts are not in attribute order"));
    }
    let same = begun_by(&trigger, first, vec![seven, yes.clone()]).map_err(|r| format!("the same node in the other order refused: {r:?}"))?;
    if same.leaf() != node.leaf() {
        return Err(String::from("one node, two orders of its facts, two leaves"));
    }
    let no = checked(&yes_no, FactValue::yes_no(false))?;
    match begun_by(&trigger, id::issue(), vec![yes, no]) {
        Err(ActionRefusal::Node(found)) if found == Refusal::FactAttributeRepeated && found.code() == "JG1000" => Ok(()),
        other => Err(format!("an attribute stated twice: want FactAttributeRepeated (JG1000), got {other:?}")),
    }
}

#[test]
fn correct_a_stored_fact_of_each_type_reads_back_as_its_checked_value() -> Result<(), String> {
    let wall = id::issue();
    let amount = base::amount::parse_minor(-250).map_err(|r| format!("an amount refused: {r:?}"))?;
    let text = text::parse("ward 7").map_err(|r| format!("a text refused: {r:?}"))?;
    let facts = vec![
        checked(&declared(FactType::Time, 0, 100)?, FactValue::time(at(42)?).map_err(|r| format!("{r:?}"))?)?,
        checked(&declared(FactType::Amount, -1000, 1000)?, FactValue::amount(amount).map_err(|r| format!("{r:?}"))?)?,
        checked(&declared(FactType::YesNo, 0, 1)?, FactValue::yes_no(false))?,
        checked(&declared(FactType::Text, 0, 20)?, FactValue::text("ward 7").map_err(|r| format!("{r:?}"))?)?,
        checked(&declared(FactType::Bytes, 0, 4)?, FactValue::bytes(vec![0, 255]).map_err(|r| format!("{r:?}"))?)?,
        checked(&declared(FactType::Number, -9, 9)?, FactValue::number(-3))?,
    ];
    let node = begin(wall, facts)?;
    for row in node.state().fact_rows() {
        if good("a fact row read back", FactRow::<base::mark::Read>::read(&Row::<Loose>::of(&row)?))? != row.kept() {
            return Err(format!("a stored fact read back as another: {row:?}"));
        }
    }
    let values: Vec<&FactValue> = node.facts().into_iter().map(CheckedFact::value).collect();
    if !values.contains(&&FactValue::text(text).map_err(|r| format!("{r:?}"))?) || !values.contains(&&FactValue::amount(amount).map_err(|r| format!("{r:?}"))?) {
        return Err(String::from("a checked value is not held as it was checked"));
    }
    let number = node.state().fact_rows().into_iter().find(|row| row.fact().fact_type() == FactType::Number).ok_or("no number fact")?;
    let mut unknown = Row::<Loose>::of(&number)?;
    unknown.set(&FactColumn::FactType, Cell::Int(9))?;
    want_coded("a stored type number no type has", FactRow::<base::mark::Read>::read(&unknown), Refusal::FactTagUnknown, "JG1001")?;
    let mut short = Row::<Loose>::of(&number)?;
    short.set(&FactColumn::Value, Cell::Bytes(vec![1, 2, 3]))?;
    want_coded("a stored number of 3 bytes", FactRow::<base::mark::Read>::read(&short), Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength), "JG318")
}

#[test]
fn correct_a_stored_node_is_held_to_its_leaf() -> Result<(), String> {
    let wall = id::issue();
    let node = begin(wall, vec![flag(true)?, checked(&declared(FactType::Text, 1, 10)?, FactValue::text("ward").map_err(|r| format!("{r:?}"))?)?])?;
    let header = good("the header read back", Header::<base::mark::Read>::read(&Row::<Loose>::of(node.header())?))?;
    let mut row = Row::<Loose>::of(node.state().version())?;
    let version = good("the version read back", VersionRow::<base::mark::Read>::read(&row))?;
    let rows: Vec<FactRow> = node.state().fact_rows();
    let rebuilt = good("the node assembled", Node::assemble(header.clone(), version.clone(), rows.clone()))?;
    if rebuilt != node.stored_form() {
        return Err(String::from("an assembled node differs from the one stored"));
    }
    let mut stored = Vec::new();
    for fact_row in &rows {
        stored.push(good("a fact row read back", FactRow::<base::mark::Read>::read(&Row::<Loose>::of(fact_row)?))?);
    }
    let _again = good("the node from rows read back", Node::assemble(header.clone(), version.clone(), stored))?;
    row.set(&VersionColumn::Time, Cell::Time(at(11)?))?;
    let altered = good("the altered version", VersionRow::<base::mark::Read>::read(&row))?;
    want_coded("a version whose time was changed", Node::assemble(header.clone(), altered, rows.clone()), Refusal::NodeLeafMismatch, "JG1003")?;
    let other = begin(wall, vec![flag(true)?])?;
    want_coded(
        "a fact row of another node",
        Node::assemble(header.clone(), version, other.state().fact_rows()),
        Refusal::FactOfAnotherNode,
        "JG1004",
    )
}

#[test]
fn correct_the_tables_name_their_keys_and_the_node_holds_no_membership_column() -> Result<(), String> {
    let nodes = <Header>::table().to_string(PostgresQueryBuilder);
    let versions = <VersionRow>::table().to_string(PostgresQueryBuilder);
    let facts = <FactRow>::table().to_string(PostgresQueryBuilder);
    let members = <Change>::table().to_string(PostgresQueryBuilder);
    for (what, sql, need) in [
        ("nodes", &nodes, "nodes_key"),
        ("node versions", &versions, "node_versions_head"),
        ("node versions", &versions, "node_versions_node"),
        ("node versions", &versions, "node_versions_version_from_one"),
        ("node facts", &facts, "node_facts_version"),
        ("node facts", &facts, "\"stance\""),
        ("memberships", &members, "memberships_once"),
        ("memberships", &members, "memberships_line_from_one"),
    ] {
        if !sql.contains(need) {
            return Err(format!("the {what} table lacks {need}: {sql}"));
        }
    }
    if facts.contains("\"asserted\"") {
        return Err(format!("the node facts table still names the retired asserted column: {facts}"));
    }
    if nodes.contains("member") || nodes.contains("amount") || nodes.contains("leaf") {
        return Err(format!("the nodes table holds a member, a value or a copy of a version's leaf: {nodes}"));
    }
    Ok(())
}

fn versioned(node: &Node<CheckedFact>, tx: Uuid, micros: i64, facts: Vec<Statement<CheckedFact>>) -> Result<Result<State<CheckedFact>, Refusal>, String> {
    let by = common::applied(&common::proven(node.header().wall(), micros)?, tx, micros)?;
    Ok({ let hd = (by.header()).clone(); State::following(node.header(), &node.state().last(), hd.wall(), hd.id(), hd.time(), facts) })
}

#[test]
fn connected_a_node_version_is_made_by_a_transaction_of_its_own_wall() -> Result<(), String> {
    let wall = id::issue();
    let node = begin(wall, Vec::new())?;
    let elsewhere = common::applied(&common::proven(id::issue(), 20)?, id::issue(), at(20)?)?;
    want_coded(
        "a version by another wall's transaction",
        { let hd = (elsewhere.header()).clone(); State::following(node.header(), &node.state().last(), hd.wall(), hd.id(), hd.time(), vec![Statement::assert(flag(true)?)]) },
        Refusal::VersionOfAnotherWall,
        "JG1009",
    )?;
    let own = common::applied(&common::proven(wall, 20)?, id::issue(), at(20)?)?;
    good("a version by its own wall's transaction", { let hd = (own.header()).clone(); State::following(node.header(), &node.state().last(), hd.wall(), hd.id(), hd.time(), vec![Statement::assert(flag(true)?)]) })
        .map(|_made| ())
}

#[test]
fn correct_a_node_state_is_a_chain_of_versions_each_rolling_the_last_leaf() -> Result<(), String> {
    let wall = id::issue();
    let yes_no = declared(FactType::YesNo, 0, 1)?;
    let node = begin(wall, vec![checked(&yes_no, FactValue::yes_no(true))?])?;
    let first = node.state().version();
    if first.version() != version::FIRST {
        return Err(String::from("a node does not begin at version 1"));
    }
    let tx = id::issue();
    let second = good("version 2", versioned(&node, tx, 20, vec![Statement::retract(checked(&yes_no, FactValue::yes_no(true))?)])?)?;
    if second.version().version() != 2 || second.version().leaf() == first.leaf() {
        return Err(String::from("version 2 is not numbered after version 1 with its own leaf"));
    }
    let rows: Vec<FactRow> = second.fact_rows();
    if rows.iter().any(|row| row.stance() != Stance::Retract) {
        return Err(String::from("a taken-back fact is not stored as taken back"));
    }
    let mut read = Vec::new();
    for row in &rows {
        read.push(good("a version 2 fact read back", FactRow::<base::mark::Read>::read(&Row::<Loose>::of(row)?))?);
    }
    let version = good("version 2 read back", VersionRow::<base::mark::Read>::read(&Row::<Loose>::of(second.version())?))?;
    let again = good("version 2 assembled after version 1", State::assemble(node.header(), &node.state().last(), version.clone(), read))?;
    if again != second.stored_form() {
        return Err(String::from("an assembled version differs from the one written"));
    }
    want_coded(
        "version 2 assembled as if it were the first",
        State::assemble(node.header(), &Last::Never, version, rows),
        Refusal::VersionOfAnotherNode,
        "JG1005",
    )?;
    let other = begin(wall, Vec::new())?;
    want_coded(
        "a version after another node's last",
        { let hd = (common::applied(&common::proven(wall, 20)?, tx, at(20)?)?.header()).clone(); State::following(node.header(), &other.state().last(), hd.wall(), hd.id(), hd.time(), vec![Statement::assert(flag(true)?)]) },
        Refusal::VersionOfAnotherNode,
        "JG1005",
    )?;
    want_coded("a version before the last", versioned(&node, tx, 9, vec![Statement::assert(flag(true)?)])?, Refusal::Unit(base::refusal::Refusal::ClockWentBack), "JG204")?;
    want_coded("a version that changes nothing", versioned(&node, tx, 20, Vec::new())?, Refusal::VersionWithoutChange, "JG1007")?;
    want_coded(
        "a node that begins by taking a fact back",
        { let hd = (common::applied(&common::proven(wall, 10)?, tx, at(10)?)?.header()).clone(); State::following(other.header(), &Last::Never, hd.wall(), hd.id(), hd.time(), vec![Statement::retract(flag(true)?)]) },
        Refusal::FactRetractedAtStart,
        "JG1008",
    )
}

#[test]
fn correct_the_current_row_names_the_last_version_with_its_leaf() -> Result<(), String> {
    let wall = id::issue();
    let node = begin(wall, vec![flag(true)?])?;
    let second = good("version 2", versioned(&node, id::issue(), 30, vec![Statement::assert(flag(false)?)])?)?;
    let current = second.current();
    if !current.is_of(second.version()) || current.is_of(node.state().version()) {
        return Err(String::from("the current row is not of the last version only"));
    }
    if good("the current row read back", Current::<base::mark::Read>::read(&Row::<Loose>::of(&current)?))? != current.kept() {
        return Err(String::from("a current row read back as another"));
    }
    let sql = <Current>::table().to_string(PostgresQueryBuilder);
    for need in ["node_current_key", "node_current_version", "\"leaf\""] {
        if !sql.contains(need) {
            return Err(format!("the current table lacks {need}: {sql}"));
        }
    }
    Ok(())
}

#[test]
fn correct_an_approval_is_checked_and_held_as_a_yes_or_no_fact_of_the_node() -> Result<(), String> {
    let wall = id::issue();
    let decides = declared(FactType::YesNo, 0, 1)?;
    let approval = decides.approve(Decision::Approved).map_err(|r| format!("an approval refused: {r:?}"))?;
    if approval.attribute() != decides.attribute() || approval.decision() != Decision::Approved {
        return Err(String::from("an approval does not hold its attribute and its decision"));
    }
    let node = begin(wall, vec![CheckedFact::from(approval)])?;
    let held: Vec<(Uuid, &FactValue)> = node.facts().into_iter().map(|fact| (fact.attribute(), fact.value())).collect();
    if held != vec![(decides.attribute(), &FactValue::yes_no(true))] {
        return Err(format!("the approval is not the node's yes fact: {held:?}"));
    }
    let only_yes = declared(FactType::YesNo, 1, 1)?;
    match only_yes.approve(Decision::Rejected) {
        Err(FactRefusal::FactNotAllowed) => {}
        other => return Err(format!("a rejection where only yes is allowed: want FactNotAllowed, got {other:?}")),
    }
    match declared(FactType::Number, 0, 1)?.approve(Decision::Approved) {
        Err(FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch)) => Ok(()),
        other => Err(format!("an approval under a number attribute: want ValueTypeMismatch, got {other:?}")),
    }
}

#[test]
fn correct_the_act_nodes_members_are_derived_from_its_own_atoms_and_written_as_no_membership_row() -> Result<(), String> {
    let wall = id::issue();
    let ids = Ids::new(wall)?;
    let (one, two) = (id::issue(), id::issue());
    let act = ids.begun(&[one, two])?;
    let want_members = vec![
        Member::Trigger(proven(&ids.trigger)?.id()),
        Member::Action(ids.action),
        Member::Transaction(ids.transaction),
        Member::Record(one),
        Member::Record(two),
    ];
    if act.members() != want_members {
        return Err(format!("the act's members are {:?}, not its trigger, action, transaction and the two units it changed", act.members()));
    }
    if !act.changes().as_slice().is_empty() {
        return Err(String::from("an act wrote membership rows for the members of its own node"));
    }
    Ok(())
}

/// The target node, the members that join it and the changes of the one transaction `tx` that joins them: asked through the
/// request's typed part, decided against an empty roster and numbered by it, as the engine does.
fn joined(wall: Uuid, tx: Uuid, count: usize) -> Result<(Node<CheckedFact>, Vec<Member>, Changes), String> {
    let target = begin(wall, Vec::new())?;
    let mut asked = Asked::none();
    let mut members = Vec::new();
    for _each in 0..count {
        let member = begin(wall, Vec::new())?;
        asked = asked.joining(&member, &target);
        members.push(Member::Node(member.header().id()));
    }
    let found = Found::of(BTreeSet::from([target.header().id()]), members.iter().cloned().collect(), BTreeSet::new());
    let linked = asked.admit(&found, &Roster::empty(wall), wall, tx, at(20)?, checked_by(wall)?).map_err(|r| format!("a request refused: {r:?} ({})", r.code()))?;
    let changes = good("the changes", linked.into_parts(wall, tx))?.changes().clone();
    Ok((target, members, changes))
}

#[test]
fn correct_stored_membership_changes_are_held_to_their_lines_their_transaction_and_their_leaves() -> Result<(), String> {
    let (wall, tx) = (id::issue(), id::issue());
    let (_target, _members, changes) = joined(wall, tx, 2)?;
    let rows = changes.as_slice().to_vec();
    let again = good("the changes assembled", Changes::assemble(wall, tx, rows.clone()))?;
    if again != changes {
        return Err(String::from("assembled changes differ from the ones made"));
    }
    want_coded("changes of another transaction", Changes::assemble(wall, id::issue(), rows.clone()), Refusal::ChangeOfAnotherTransaction, "JG1013")?;
    let first = rows.first().ok_or("no first change")?;
    let second = rows.get(1).ok_or("no second change")?;
    let mut below = Row::<Loose>::of(first)?;
    below.set(&MembershipColumn::Line, Cell::Int(0))?;
    want_coded("a stored change on line 0", Change::<base::mark::Read>::read(&below), Refusal::ChangeLineOutOfOrder, "JG1011")?;
    let mut gapped = Row::<Loose>::of(second)?;
    gapped.set(&MembershipColumn::Line, Cell::Int(3))?;
    let skipped = good("a change on line 3", Change::<base::mark::Read>::read(&gapped))?;
    want_coded("lines 1 and 3, with no line 2", Changes::assemble(wall, tx, vec![first.kept(), skipped]), Refusal::ChangeLineOutOfOrder, "JG1011")?;
    let mut moved = Row::<Loose>::of(first)?;
    moved.set(&MembershipColumn::Place, Cell::Int(9))?;
    let altered = good("a change at another place", Change::<base::mark::Read>::read(&moved))?;
    want_coded("a change whose place was changed under its leaf", Changes::assemble(wall, tx, vec![altered, second.kept()]), Refusal::ChangeLeafMismatch, "JG1014")?;
    if good("a change read back", Change::<base::mark::Read>::read(&Row::<Loose>::of(first)?))? != first.kept() {
        return Err(String::from("a stored change read back as another"));
    }
    Ok(())
}

#[test]
fn correct_stored_membership_changes_name_each_membership_once() -> Result<(), String> {
    let (wall, tx) = (id::issue(), id::issue());
    let (_target, _members, changes) = joined(wall, tx, 2)?;
    let rows = changes.as_slice().to_vec();
    good("two memberships, each once", Changes::assemble(wall, tx, rows.clone())).map(|_changes| ())?;
    let first = rows.first().ok_or("no first change")?;
    let mut again = Row::<Loose>::of(first)?;
    again.set(&MembershipColumn::Line, Cell::Int(2))?;
    let repeated = good("the first membership again, on line 2", Change::<base::mark::Read>::read(&again))?;
    want_coded("one membership on lines 1 and 2", Changes::assemble(wall, tx, vec![first.kept(), repeated]), Refusal::ChangeRepeated, "JG1010")
}

#[test]
fn correct_a_membership_row_names_its_member_in_exactly_one_reference_column() -> Result<(), String> {
    let (wall, tx) = (id::issue(), id::issue());
    let (_target, _members, changes) = joined(wall, tx, 1)?;
    let change = changes.as_slice().first().ok_or("no change")?;
    let mut two = Row::<Loose>::of(change)?;
    two.set(&MembershipColumn::Reference(Atom::Trigger), Cell::Id(id::issue()))?;
    want_coded("a member named in two columns", Change::<base::mark::Read>::read(&two), Refusal::MemberColumnsNotOne, "JG1034")?;
    let mut none = Row::<Loose>::of(change)?;
    none.set(&MembershipColumn::Reference(change.member().atom()), Cell::Absent(Kind::Id))?;
    want_coded("a member named in no column", Change::<base::mark::Read>::read(&none), Refusal::MemberColumnsNotOne, "JG1034")?;
    if good("a row with one column", Change::<base::mark::Read>::read(&Row::<Loose>::of(change)?))? != change.kept() {
        return Err(String::from("a row naming its member once read back as another"));
    }
    Ok(())
}

#[test]
fn correct_a_roster_takes_rows_of_its_own_wall_and_changes_that_follow_what_it_holds() -> Result<(), String> {
    let (wall, tx) = (id::issue(), id::issue());
    let (_target, _members, changes) = joined(wall, tx, 2)?;
    let _own = good("a roster of the last rows of its wall", Roster::from_latest(wall, changes.as_slice()))?;
    want_coded("a row of another wall", Roster::from_latest(id::issue(), changes.as_slice()), Refusal::MembershipOfAnotherWall, "JG1022")?;
    let mut roster = Roster::empty(wall);
    good("changes that follow an empty roster", roster.absorb(&changes))?;
    let taken = roster.clone();
    want_coded("changes of another wall", roster.absorb(&Changes::none(id::issue(), tx)), Refusal::MembershipOfAnotherWall, "JG1022")?;
    want_coded("the same joins again", roster.absorb(&changes), Refusal::MembershipsOutOfStep, "JG1026")?;
    if roster != taken {
        return Err(String::from("a refused absorb changed the roster"));
    }
    Ok(())
}

#[test]
fn correct_a_member_whose_last_sequence_is_the_highest_number_cannot_leave() -> Result<(), String> {
    let wall = id::issue();
    let (target, member) = (begin(wall, Vec::new())?, begin(wall, Vec::new())?);
    let (node_id, member_of) = (target.header().id(), Member::Node(member.header().id()));
    let found = Found::of(BTreeSet::from([node_id]), BTreeSet::from([member_of.clone()]), BTreeSet::new());
    for (sequence, overflows) in [(5, false), (i64::MAX, true)] {
        let last = good("a stored change", Change::stored(wall, id::issue(), 1, node::change::Numbered::of(member_of.clone(), node_id, Step::Join, sequence, 1, 1), [0; 32]))?;
        let roster = good("a roster", Roster::from_latest(wall, &[last]))?;
        let got = Asked::none().leaving(&member, &target).admit(&found, &roster, wall, id::issue(), at(20)?, checked_by(wall)?);
        match (got, overflows) {
            (Ok(_linked), false) => {}
            (Err(found), true) if found == Cause::of_node(Refusal::CountOverflow) && found.code() == "JG1031" => {}
            (other, _) => return Err(format!("a leave after sequence {sequence}: got {other:?}")),
        }
    }
    Ok(())
}

#[test]
fn correct_a_walk_up_the_nodes_is_bounded_by_its_caller() -> Result<(), String> {
    let wall = id::issue();
    let (low, middle, high) = (id::issue(), id::issue(), id::issue());
    let joined_in = |node: Uuid, member: Uuid| good("a stored change", Change::stored(wall, id::issue(), 1, node::change::Numbered::of(Member::Node(member), node, Step::Join, 1, 1, 1), [0; 32]));
    let roster = good("a roster", Roster::from_latest(wall, &[joined_in(middle, low)?, joined_in(high, middle)?]))?;
    let walk = good("a walk with room", roster.walk(low, 2))?;
    if walk.reached() != [low, middle, high] || walk.deepest() != 2 {
        return Err(format!("the walk reached {:?}, deepest {}", walk.reached(), walk.deepest()));
    }
    want_coded("a walk of 2 levels bounded at 1", roster.walk(low, 1), Refusal::WalkTooDeep, "JG1030")
}

#[test]
fn correct_every_refusal_has_its_own_code_in_the_range() -> Result<(), String> {
    let mut seen = Vec::new();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../node/src/refusal.rs");
    for refusal in ban::table(&source, "Refusal", |code| base::code_number(code).map_err(|malformed| format!("{malformed:?}")).and_then(|number| Refusal::from_number(number).map_err(|refused| format!("{refused:?}"))), Refusal::code)? {
        let code = refusal.code();
        let digits = code.strip_prefix("JG").ok_or("no JG prefix")?;
        let number: i64 = digits.parse().map_err(|_bad| String::from("not a number"))?;
        if !(1000..1050).contains(&number) || seen.contains(&code) {
            return Err(format!("{refusal:?} has {code}, out of range or twice"));
        }
        seen.push(code);
    }
    Ok(())
}

#[test]
fn correct_a_stored_node_row_with_half_a_kind_is_refused_jg209_stored_null() -> Result<(), String> {
    use store::node::Column;
    use store::stored::Row as Cells;
    let cells = [Cell::Bytes(id::issue().as_bytes().to_vec()), Cell::Bytes(id::issue().as_bytes().to_vec()), Cell::Text(String::from("a kind")), Cell::Absent(store::stored::Kind::Int)];
    let columns = vec![Column::Wall, Column::Id, Column::Kind, Column::KindVersion];
    let got = Header::<base::mark::Read>::read(&Cells::of(columns, &cells));
    let whole = [Cell::Bytes(id::issue().as_bytes().to_vec()), Cell::Bytes(id::issue().as_bytes().to_vec()), Cell::Text(String::from("a kind")), Cell::Int(1)];
    let kept = Header::<base::mark::Read>::read(&Cells::of(vec![Column::Wall, Column::Id, Column::Kind, Column::KindVersion], &whole));
    // A row with a part of its kind absent is refused by the one column reader with StoredNull, JG209 (d11ac736 removed KindHalf;
    // the kind is one non-optional value in the type and both columns are NOT NULL). Founder, 2026-11-20: "no ssot violation.
    // storednull makes sense." and "yes. do it. no weakening".
    let refused_code = got.as_ref().err().map(Refusal::code);
    if refused_code == Some("JG209") && kept.is_ok_and(|header| header.under().name() == "a kind" && header.under().version() == 1) {
        Ok(())
    } else {
        Err(format!("half a kind: want a refusal with the code JG209 (StoredNull), got {got:?}"))
    }
}

#[test]
fn correct_a_stored_member_atom_no_atom_has_is_refused() -> Result<(), String> {
    let mut bytes = Vec::new();
    bytes.number(9);
    let mut take = bytes.as_slice();
    want_coded("a stored member atom no atom has", Member::take(&mut take), Refusal::AtomUnknown, "JG1041")
}

#[test]
fn correct_a_stored_change_step_no_step_has_is_refused() -> Result<(), String> {
    let (wall, tx) = (id::issue(), id::issue());
    let (_target, _members, changes) = joined(wall, tx, 1)?;
    let first = changes.as_slice().first().ok_or("no change")?;
    let mut row = Row::<Loose>::of(first)?;
    row.set(&MembershipColumn::Step, Cell::Int(9))?;
    want_coded("a stored change step no step has", Change::<base::mark::Read>::read(&row), Refusal::StepUnknown, "JG1042")
}

#[test]
fn correct_a_stored_ask_case_no_case_has_is_refused() -> Result<(), String> {
    let mut bytes = Vec::new();
    bytes.number(9);
    let mut take = bytes.as_slice();
    want_coded("a stored ask case no case has", Ask::take(&mut take), Refusal::AskUnknown, "JG1043")
}

#[test]
fn correct_a_stored_decision_no_decision_has_is_refused() -> Result<(), String> {
    let mut bytes = Vec::new();
    bytes.number(2);
    bytes.id(id::issue());
    bytes.number(9);
    let mut take = bytes.as_slice();
    want_coded("a stored decision no decision has", Ask::take(&mut take), Refusal::DecisionUnknown, "JG1044")
}

#[test]
fn correct_a_stored_beginning_with_no_member_is_refused() -> Result<(), String> {
    let mut bytes = Vec::new();
    bytes.id(id::issue());
    bytes.id(id::issue());
    bytes.count(0);
    bytes.count(0);
    bytes.count(0);
    Pinned::of("Node", 1).map_err(|r| format!("a pinned kind refused: {r:?}"))?.put(&mut bytes);
    let mut take = bytes.as_slice();
    want_coded("a stored beginning with no member", Beginning::take(&mut take), Refusal::BeginningWithoutMember, "JG1045")
}
