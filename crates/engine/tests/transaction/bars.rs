//! The transaction unit against the bars that need no database (founder-rulings.md#transaction and #value, rules 1, 2 and 5): each
//! check names its bar and asserts the exact refusal beside a good case, so a refusal cannot pass for the wrong reason.
//! Written before the code; no check is changed to pass.

use support::NetsOf as _;
use store::stored::Reads;
use base::id as measure;
use sea_query::PostgresQueryBuilder;
use engine::cause::Cause;
use record::path::Move;
use transaction::path::Row as PathRow;
use transaction::refusal::Refusal;
use trigger::claim::{Claim, Named};
use trigger::key::{HeldKey, KeyEnd, KeyNamed, OriginKey};
use record::refusal::Refusal as RecordRefusal;
use trigger::refusal::Refusal as TriggerRefusal;
use trigger::Proven;
use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Kind, Lends, Stored};
use base::time;
use transaction::outcome::Outcome;
use transaction::Header;
use transaction::Transaction;
pub(crate) use fixture::shared::{at};
use support::row::{good, want, Row, Strict};

/// The refusals of the `coded!` table of `table` in `file` (under crates/), read from the source and back through the table
/// (ban 19: no atom holds a list of its refusals).
fn own<R: std::fmt::Debug>(file: &str, table: &str, read: impl Fn(i64) -> Result<R, base::refusal::Refusal>, code: impl Fn(&R) -> &'static str) -> Result<Vec<R>, String> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file);
    ban::table(&source, table, |text| base::code_number(text).map_err(|malformed| format!("{malformed:?}")).and_then(|number| read(number).map_err(|refused| format!("{refused:?}"))), code)
}

fn amount(minor: i64) -> Result<i64, String> {
    good("an amount", base::amount::parse_minor(minor).map_err(Refusal::Unit))
}

/// The trigger a transaction names: signed by its origin and proven, with the wall, agent and action given.
fn trigger_of(wall: Uuid, agent: Uuid, action: Uuid) -> Result<Proven, String> {
    let origin = id::issue();
    let key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[3_u8; 32])
        .map_err(|r| format!("a key refused: {r:?}"))?;
    let payload = Domain::Action.leaf(&[Field::Text("pay".into())]).map_err(|r| format!("a leaf refused: {r:?}"))?;
    let claim = Claim::new(&key, |named| match named { Named::Wall => wall, Named::Id => id::issue(), Named::Agent => agent, Named::Action => action }, payload, trigger::claim::Custom::Absent).map_err(|r: TriggerRefusal| format!("a claim refused: {r:?}"))?;
    let received = claim.sign(&key).map_err(|r: TriggerRefusal| format!("signing refused: {r:?}"))?;
    received.verify(&fixture::keys::keys(wall, &[HeldKey::new(key.public(), at(1)?, KeyEnd::Open).map_err(|r| format!("a held key refused: {r:?}"))?]).map_err(|r| format!("a key set refused: {r:?}"))?, at(2)?, base::fact::Facts::None).map_err(|r| format!("a proof refused: {r:?}"))
}

/// Two measures, each moved between units.
struct World {
    wall: Uuid,
    agent: Uuid,
    action: Uuid,
    trigger: Proven,
    money: Uuid,
    goods: Uuid,
    shop: Uuid,
    till: Uuid,
    shelf: Uuid,
}

impl World {
    fn new() -> Result<Self, String> {
        let wall = id::issue();
        let agent = id::issue();
        let action = id::issue();
        Ok(Self {
            wall,
            agent,
            action,
            trigger: trigger_of(wall, agent, action)?,
            money: measure::issue(),
            goods: measure::issue(),
            shop: id::issue(),
            till: id::issue(),
            shelf: id::issue(),
        })
    }

    fn pay(&self, minor: i64) -> Result<Vec<Move>, String> {
        let opposite = minor.checked_neg().ok_or_else(|| String::from("no opposite"))?;
        Ok(vec![
            Move::declared(self.money, amount(minor)?, self.shop, self.till).map_err(|r| format!("a move refused: {r:?}"))?,
            Move::declared(self.money, amount(opposite)?, self.till, self.shop).map_err(|r| format!("a move refused: {r:?}"))?,
        ])
    }

    fn goods_moved(&self, minor: i64) -> Result<Vec<Move>, String> {
        let opposite = minor.checked_neg().ok_or_else(|| String::from("no opposite"))?;
        Ok(vec![
            Move::declared(self.goods, amount(minor)?, self.shelf, self.till).map_err(|r| format!("a move refused: {r:?}"))?,
            Move::declared(self.goods, amount(opposite)?, self.till, self.shelf).map_err(|r| format!("a move refused: {r:?}"))?,
        ])
    }

    /// A sale: 500 of money and 3 of goods, four paths.
    fn sale(&self) -> Result<Vec<Move>, String> {
        let mut moves = self.pay(500)?;
        moves.extend(self.goods_moved(3)?);
        Ok(moves)
    }

    fn apply(&self, id: Uuid, reason: &str, at_time: i64, moves: Vec<Move>) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, Refusal> {
        let time = time::parse(at_time).map_err(Refusal::Unit)?;
        Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&self.trigger), id, reason, time, record::start::Under::of("Transaction", 1).map_err(Refusal::from)?, transaction::changes::Changes::of(moves, base::fact::Facts::None, record::effect::Effect::Changes, transaction::changes::Asked::none())?)
    }
}

fn new_id() -> Uuid {
    id::issue()
}

#[test]
fn correct_an_applied_transaction_takes_its_wall_from_its_trigger_and_numbers_its_lines_from_1() -> Result<(), String> {
    let w = World::new()?;
    let tx = good("a balanced transaction", w.apply(new_id(), "sold a part", 7, w.sale()?))?;
    let h = tx.header();
    if h.wall() != w.wall || h.trigger() != w.trigger.id() {
        return Err(String::from("the transaction does not name its trigger's wall and id"));
    }
    if h.time() != 7 || h.reason() != "sold a part" || h.outcome() != Outcome::<engine::cause::Cause>::Applied {
        return Err(String::from("the transaction changed its time, reason or outcome"));
    }
    let lines: Vec<i64> = tx.paths().iter().map(|p| p.line()).collect();
    if lines != [1, 2, 3, 4] {
        return Err(format!("lines are {lines:?}, want 1 to 4"));
    }
    good("its header agrees with its trigger", h.agrees_with({ let t = &w.trigger; t.wall() }, { let t = &w.trigger; t.id() }))
}

#[test]
fn correct_each_measure_nets_to_zero_by_the_path_itself_and_a_single_path_is_applied() -> Result<(), String> {
    let w = World::new()?;
    // A path lowers the unit it leaves and raises the unit it reaches by one amount (design.md, section 5), so a path alone is a
    // transfer, and two measures never net against each other.
    let one = vec![Move::declared(w.money, amount(5)?, w.shop, w.till).map_err(|r| format!("a move refused: {r:?}"))?];
    let alone = good("one path alone", w.apply(new_id(), "sold", 7, one))?;
    let nets = good("its nets", alone.nets())?;
    if nets.of_unit(w.shop) != [(w.money, -5)] || nets.of_unit(w.till) != [(w.money, 5)] || nets.units().len() != 2 {
        return Err(format!("one path of 5 did not lower the shop and raise the till by 5: {nets:?}"));
    }
    let mut moves = w.pay(500)?;
    moves.push(Move::declared(w.goods, amount(3)?, w.shelf, w.till).map_err(|r| format!("a move refused: {r:?}"))?);
    moves.push(Move::declared(w.goods, amount(-2)?, w.till, w.shelf).map_err(|r| format!("a move refused: {r:?}"))?);
    let short = good("goods of 3 and 2 in the same direction", w.apply(new_id(), "sold", 7, moves))?;
    let nets = good("its nets", short.nets())?;
    if nets.of_unit(w.shelf) != [(w.goods, -5)] || nets.of_unit(w.till).len() != 2 {
        return Err(format!("goods of 3 and -2 along one way are not 5 from the shelf, beside the money: {nets:?}"));
    }
    let across = vec![Move::declared(w.money, amount(5)?, w.shop, w.till).map_err(|r| format!("a move refused: {r:?}"))?, Move::declared(w.goods, amount(-5)?, w.till, w.shop).map_err(|r| format!("a move refused: {r:?}"))?];
    let two = good("a path in each of two measures", w.apply(new_id(), "sold", 7, across))?;
    let nets = good("its nets", two.nets())?;
    if nets.of_unit(w.shop) != [(w.goods, -5), (w.money, -5)] && nets.of_unit(w.shop) != [(w.money, -5), (w.goods, -5)] {
        return Err(format!("two measures netted against each other: {nets:?}"));
    }
    good("a sale", w.apply(new_id(), "sold", 7, w.sale()?)).map(|_ok| ())
}

#[test]
fn correct_a_move_of_the_smallest_amount_is_refused_where_it_is_made_and_the_largest_is_made() -> Result<(), String> {
    let w = World::new()?;
    // A move's amount goes through the one parser of an amount where the move is made, as its stored row is read back
    // (`Path::stored`): the record never holds a path whose row it would refuse to read.
    want(
        "a move of the smallest amount",
        Move::declared(w.money, i64::MIN, w.shop, w.till).map_err(Refusal::from),
        Refusal::Unit(UnitRefusal::AmountOutOfRange),
    )?;
    let largest = good("a move of the largest amount", Move::declared(w.money, i64::MAX, w.shop, w.till).map_err(Refusal::from))?;
    if largest.amount() == i64::MAX { Ok(()) } else { Err(format!("the largest amount was made as {}", largest.amount())) }
}

#[test]
fn correct_a_net_past_64_bits_is_exact_in_the_nets_and_refused_when_its_holding_is_made_and_the_smallest_amount_is_refused() -> Result<(), String> {
    let w = World::new()?;
    want("the smallest amount cannot be negated", base::amount::parse_minor(i64::MIN).map_err(Refusal::Unit), Refusal::Unit(base::refusal::Refusal::AmountOutOfRange))?;
    let max = amount(i64::MAX)?;
    let negative = amount(-i64::MAX)?;
    let sides = std::collections::BTreeMap::from([
        (w.shop, record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Allowed)),
        (w.till, record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Allowed)),
    ]);
    let holdings_of = |tx: &Transaction<engine::cause::Cause, base::mark::Lent>| -> Result<Result<record::value::Holdings, RecordRefusal>, String> {
        let nets = tx.nets().map_err(|r| format!("nets refused: {r:?}"))?;
        Ok(record::value::Holdings::of(&nets, &sides, &std::collections::BTreeMap::new(), &mut record::line::Lines::begin()))
    };
    // The nets are 128 bits (design.md, section 5): two of the largest amounts to one unit are exact there, and the transaction
    // unit refuses nothing; the holding made from the net is refused, since a balance is 64 bits (JG301).
    let up = vec![Move::declared(w.money, max, w.shop, w.till).map_err(|r| format!("a move refused: {r:?}"))?, Move::declared(w.money, max, w.shop, w.till).map_err(|r| format!("a move refused: {r:?}"))?];
    let two_largest = good("two largest amounts", w.apply(new_id(), "x", 7, up))?;
    if good("its nets", two_largest.nets())?.of_unit(w.till) != [(w.money, 2 * i128::from(i64::MAX))] {
        return Err(String::from("two largest amounts to one unit are not exact in the nets"));
    }
    if holdings_of(&two_largest)? != Err(RecordRefusal::AmountOverflow) {
        return Err(String::from("a net past 64 bits was not refused when its holding was made"));
    }
    let down = vec![Move::declared(w.money, negative, w.till, w.shop).map_err(|r| format!("a move refused: {r:?}"))?, Move::declared(w.money, negative, w.till, w.shop).map_err(|r| format!("a move refused: {r:?}"))?];
    let two_smallest = good("two smallest amounts", w.apply(new_id(), "x", 7, down))?;
    if holdings_of(&two_smallest)? != Err(RecordRefusal::AmountOverflow) {
        return Err(String::from("a net below 64 bits was not refused when its holding was made"));
    }
    // Beside them: a net that fits, the largest amount alone, makes its holdings.
    let exact = vec![Move::declared(w.money, max, w.shop, w.till).map_err(|r| format!("a move refused: {r:?}"))?];
    let balanced = good("the largest amount and its opposite", w.apply(new_id(), "x", 7, exact))?;
    if holdings_of(&balanced)?.map_err(|r| format!("holdings refused: {r:?}"))?.by_unit().count() != 2 {
        return Err(String::from("the largest amount moved did not change both units"));
    }
    Ok(())
}

#[test]
fn correct_a_blank_reason_is_refused_by_the_one_list_of_white_space_the_trigger_shares() -> Result<(), String> {
    let w = World::new()?;
    for blank in ["", " ", "\t\n", "\u{3000}", "\u{00A0}\u{2009}"] {
        want(blank, w.apply(new_id(), blank, 7, w.pay(5)?), Refusal::ReasonBlank)?;
        if !base::blank::is_blank(blank) {
            return Err(format!("{blank:?} is a blank reason but not blank by the trigger's list"));
        }
    }
    let kept = good("a reason with white space inside", w.apply(new_id(), " paid in full ", 7, w.pay(5)?))?;
    if kept.header().reason() == " paid in full " { Ok(()) } else { Err(String::from("a reason was changed by its parser")) }
}

#[test]
fn correct_a_refused_transaction_moves_nothing_and_a_refused_one_with_paths_is_refused() -> Result<(), String> {
    let w = World::new()?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let time = at(7)?;
    let tx = good("a refusal with none", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "refused", time, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause.clone(),base::fact::Facts::None))?;
    if !tx.paths().is_empty() || tx.header().outcome() != Outcome::<engine::cause::Cause>::Refused(cause.clone()) {
        return Err(String::from("a refused transaction holds paths or lost its cause"));
    }
    let row = Row::<Strict>::of(tx.header())?;
    let want_cause = Cell::Int(Refusal::PathUnitUnknown.number());
    if row.named("refusal_code")? != &want_cause {
        return Err(String::from("a refused transaction does not store its refusal's number"));
    }
    let applied = good("an applied one", w.apply(new_id(), "sold", 7, w.pay(5)?))?;
    if Row::<Strict>::of(applied.header())?.named("refusal_code")? != &Cell::Absent(Kind::Int) {
        return Err(String::from("an applied transaction does not state its refusal absent"));
    }
    Ok(())
}

#[test]
fn connected_a_header_that_names_another_agent_action_wall_or_trigger_than_its_own_is_refused() -> Result<(), String> {
    let w = World::new()?;
    let tx = good("a transaction", w.apply(new_id(), "sold", 7, w.pay(5)?))?;
    let swapped_agent = trigger_of(w.wall, id::issue(), w.action)?;
    want("another agent", tx.header().agrees_with({ let t = &swapped_agent; t.wall() }, { let t = &swapped_agent; t.id() }), Refusal::TriggerDisagrees)?;
    let swapped_action = trigger_of(w.wall, w.agent, id::issue())?;
    want("another action", tx.header().agrees_with({ let t = &swapped_action; t.wall() }, { let t = &swapped_action; t.id() }), Refusal::TriggerDisagrees)?;
    let other_wall = trigger_of(id::issue(), w.agent, w.action)?;
    want("another wall", tx.header().agrees_with({ let t = &other_wall; t.wall() }, { let t = &other_wall; t.id() }), Refusal::TriggerDisagrees)?;
    want("another trigger", tx.header().agrees_with({ let t = &trigger_of(w.wall, w.agent, w.action)?; t.wall() }, { let t = &trigger_of(w.wall, w.agent, w.action)?; t.id() }), Refusal::TriggerDisagrees)
}

#[test]
fn deterministic_the_same_inputs_give_the_same_leaf_and_any_changed_field_changes_it() -> Result<(), String> {
    let w = World::new()?;
    let id = new_id();
    let leaf = |tx: Result<Transaction<engine::cause::Cause, base::mark::Lent>, Refusal>| good("a transaction", tx).map(|t| t.leaf());
    let on = |trigger: &Proven, id: Uuid, reason: &str, time: i64, outcome: Outcome<engine::cause::Cause>, moves: Vec<Move>| {
        let time = time::parse(time).map_err(Refusal::Unit)?;
        match outcome {
            Outcome::<engine::cause::Cause>::Applied => Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(trigger), id, reason, time, record::start::Under::of("Transaction", 1).map_err(Refusal::from)?, transaction::changes::Changes::of(moves, base::fact::Facts::None, record::effect::Effect::Changes, transaction::changes::Asked::none())?),
            Outcome::<engine::cause::Cause>::Refused(cause) => Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(trigger), id, reason, time, record::start::Under::of("Transaction", 1).map_err(Refusal::from)?, cause, base::fact::Facts::None),
        }
    };
    let one = leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?;
    if one != leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))? {
        return Err(String::from("the same inputs gave two leaves"));
    }
    let mut reordered = w.sale()?;
    reordered.reverse();
    let mut added = w.sale()?;
    added.extend(w.pay(1)?);
    let mut other_unit = w.pay(500)?;
    other_unit.push(Move::declared(w.goods, amount(3)?, w.shelf, w.shop).map_err(|r| format!("a move refused: {r:?}"))?);
    other_unit.push(Move::declared(w.goods, amount(-3)?, w.shop, w.shelf).map_err(|r| format!("a move refused: {r:?}"))?);
    let mut other_measure = w.pay(500)?;
    let another = measure::issue();
    other_measure.push(Move::declared(another, amount(3)?, w.shelf, w.till).map_err(|r| format!("a move refused: {r:?}"))?);
    other_measure.push(Move::declared(another, amount(-3)?, w.till, w.shelf).map_err(|r| format!("a move refused: {r:?}"))?);
    let mut other_amount = w.pay(501)?;
    other_amount.extend(w.goods_moved(3)?);
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let other = Cause::Record(RecordRefusal::AmountOverflow);
    let variants = [
        ("transaction id", leaf(on(&w.trigger, new_id(), "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("trigger", leaf(on(&trigger_of(w.wall, w.agent, w.action)?, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("agent", leaf(on(&trigger_of(w.wall, id::issue(), w.action)?, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("action", leaf(on(&trigger_of(w.wall, w.agent, id::issue())?, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("wall", leaf(on(&trigger_of(id::issue(), w.agent, w.action)?, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("reason", leaf(on(&w.trigger, id, "sold it", 7, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("time", leaf(on(&w.trigger, id, "sold", 8, Outcome::<engine::cause::Cause>::Applied, w.sale()?))?),
        ("outcome", leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Refused(cause.clone()), Vec::new()))?),
        ("order of paths", leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, reordered))?),
        ("an added pair of paths", leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, added))?),
        ("a unit of a path", leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, other_unit))?),
        ("a measure of a path", leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, other_measure))?),
        ("an amount of a path", leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Applied, other_amount))?),
    ];
    for (name, changed) in variants {
        if changed == one {
            return Err(format!("a changed {name} gave the same leaf"));
        }
    }
    let refused = leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Refused(cause.clone()), Vec::new()))?;
    let again = leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Refused(cause.clone()), Vec::new()))?;
    let another_cause = leaf(on(&w.trigger, id, "sold", 7, Outcome::<engine::cause::Cause>::Refused(other), Vec::new()))?;
    if refused == again && refused != another_cause {
        Ok(())
    } else {
        Err(String::from("a refusal's leaf is not fixed by its inputs and changed by its cause"))
    }
}

/// The rows the engine would read back for one transaction: its header row and its path rows.
fn stored(tx: &Transaction<engine::cause::Cause, base::mark::Lent>) -> Result<(Row, Vec<Row>), String> {
    let paths = tx.rows().iter().map(Row::of).collect::<Result<Vec<Row>, String>>()?;
    Ok((Row::<Strict>::of(tx.header())?, paths))
}

/// The rows read back and assembled: a stored value the unit's parser refuses is refused when it is read, by its own
/// variant, and a refusal across rows is refused when they are assembled.
fn assembled(trigger: &Proven, header: &Row, paths: &[Row]) -> Result<Result<Transaction<engine::cause::Cause, base::mark::Read>, Refusal>, String> {
    let header = match Header::<engine::cause::Cause, base::mark::Read>::read(header) {
        Ok(header) => header,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let mut rows = Vec::new();
    for row in paths {
        match PathRow::<base::mark::Read>::read(row) {
            Ok(held) if held.transaction() == header.id() && held.wall() == header.wall() => rows.push(held.into_path()),
            Ok(_another_transactions_row) => {}
            Err(refusal) => return Ok(Err(refusal)),
        }
    }
    Ok(Transaction::<engine::cause::Cause, _>::assemble(header, transaction::Trigged::by(trigger), rows, Vec::new()))
}

fn sale(w: &World) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, String> {
    good("a transaction", w.apply(new_id(), "sold", 7, w.sale()?))
}

#[test]
fn audited_a_stored_transaction_is_assembled_from_its_rows_in_any_order_and_missing_or_doubled_rows_are_refused() -> Result<(), String> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let (header_row, mut path_rows) = stored(&tx)?;
    let own = good("its own rows", assembled(&w.trigger, &header_row, &path_rows)?)?;
    if own != tx.kept() {
        return Err(String::from("the assembled transaction is not the stored one"));
    }
    path_rows.reverse();
    let backwards = good("rows in any order", assembled(&w.trigger, &header_row, &path_rows)?)?;
    if backwards != tx.kept() {
        return Err(String::from("the order the store returns rows in changed the transaction"));
    }
    let (_h, rows) = stored(&tx)?;
    let first_two: Vec<Row> = rows.into_iter().take(2).collect();
    want("the last two rows missing", assembled(&w.trigger, &header_row, &first_two)?, Refusal::LeafMismatch)?;
    let (_h, rows) = stored(&tx)?;
    let first_three: Vec<Row> = rows.into_iter().take(3).collect();
    want("the last row missing", assembled(&w.trigger, &header_row, &first_three)?, Refusal::LeafMismatch)?;
    let (_h, rows) = stored(&tx)?;
    let (_h, again) = stored(&tx)?;
    let first = again.into_iter().take(1).collect::<Vec<Row>>();
    let doubled: Vec<Row> = rows.into_iter().chain(first).collect();
    want("a line twice", assembled(&w.trigger, &header_row, &doubled)?, Refusal::LineOutOfOrder)
}

#[test]
fn audited_a_changed_stored_row_is_refused_by_the_check_that_sees_it() -> Result<(), String> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let (header_row, _paths) = stored(&tx)?;
    let with_path_changed = |column: &str, cell: Cell, which: usize| -> Result<Result<Transaction<engine::cause::Cause, base::mark::Read>, Refusal>, String> {
        let (_h, mut rows) = stored(&tx)?;
        rows.get_mut(which).ok_or_else(|| String::from("no such path"))?.replace(column, cell)?;
        assembled(&w.trigger, &header_row, &rows)
    };
    want("a unit changed, still balanced", with_path_changed("from_unit_id", Cell::Id(id::issue()), 0)?, Refusal::LeafMismatch)?;
    want("an amount changed", with_path_changed("amount", Cell::Int(501), 0)?, Refusal::LeafMismatch)?;
    want("the smallest amount", with_path_changed("amount", Cell::Int(i64::MIN), 0)?, Refusal::Unit(base::refusal::Refusal::AmountOutOfRange))?;
    want("line 0", with_path_changed("line", Cell::Int(0), 0)?, Refusal::Record(RecordRefusal::LineBelowOne))?;
    want("a line skipped", with_path_changed("line", Cell::Int(9), 3)?, Refusal::LineOutOfOrder)?;
    want("a path of another transaction is no row of this one", with_path_changed("transaction_id", Cell::Id(id::issue()), 1)?, Refusal::LineOutOfOrder)?;
    let (_h, paths) = stored(&tx)?;
    let mut changed = Row::<Strict>::of(tx.header())?;
    changed.replace("reason", Cell::Text(String::from("another reason")))?;
    want("a reason changed", assembled(&w.trigger, &changed, &paths)?, Refusal::LeafMismatch)?;
    let mut blank = Row::<Strict>::of(tx.header())?;
    blank.replace("reason", Cell::Text(String::from(" ")))?;
    want("a stored blank reason", assembled(&w.trigger, &blank, &paths)?, Refusal::ReasonBlank)
}

#[test]
fn audited_a_refused_header_with_stored_paths_is_refused() -> Result<(), String> {
    let w = World::new()?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let refused = good("a refusal", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause.clone(),base::fact::Facts::None))?;
    let applied = sale(&w)?;
    let (_h, mut paths) = stored(&applied)?;
    for row in &mut paths {
        row.replace("transaction_id", Cell::Id(refused.header().id()))?;
    }
    let (header_row, _none) = stored(&refused)?;
    want("rows under a refused header", assembled(&w.trigger, &header_row, &paths)?, Refusal::RefusedMovesValue)
}

#[test]
fn audited_a_stored_cause_is_read_back_as_the_same_cause() -> Result<(), String> {
    let w = World::new()?;
    let causes = [
        Cause::Unit(UnitRefusal::IdNotVersion7),
        Cause::Trigger(TriggerRefusal::ProofDoesNotMatch),
        Cause::Record(RecordRefusal::AmountOverflow),
    ];
    for cause in causes {
        let tx = good("a refusal", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause.clone(),base::fact::Facts::None))?;
        let (header_row, _none) = stored(&tx)?;
        let again = good("its own rows", assembled(&w.trigger, &header_row, &[])?)?;
        if again.header().outcome() != Outcome::<engine::cause::Cause>::Refused(cause.clone()) || again != tx.kept() {
            return Err(format!("{cause:?} was read back as {:?}", again.header().outcome()));
        }
    }
    let tx = good("a refusal", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, Cause::Unit(UnitRefusal::IdMalformed), base::fact::Facts::None))?;
    let (mut header_row, _none) = stored(&tx)?;
    header_row.replace("refusal_code", Cell::Int(999))?;
    match Header::<engine::cause::Cause, base::mark::Read>::read(&header_row) {
        Err(Refusal::CauseNumberUnknown) => Ok(()),
        other => Err(format!("a stored number no refusal holds: want CauseNumberUnknown, got {other:?}")),
    }
}

#[test]
fn correct_a_refusal_built_as_refused_carries_no_path_and_its_reason_is_held() -> Result<(), String> {
    let w = World::new()?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let made = good("a refusal built as refused", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause.clone(),base::fact::Facts::None))?;
    if !made.paths().is_empty() || made.header().outcome() != Outcome::<engine::cause::Cause>::Refused(cause.clone()) {
        return Err(String::from("a refusal built as refused carries a path or another outcome"));
    }
    want("a blank reason on a refusal", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), " ", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause.clone(),base::fact::Facts::None), Refusal::ReasonBlank)
}

#[test]
fn connected_the_tables_are_typed_with_keys_a_trigger_reference_and_line_checks() -> Result<(), String> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let transactions = <Header<engine::cause::Cause, base::mark::Lent> as Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["CREATE TABLE \"transactions\"", "PRIMARY KEY", "FOREIGN KEY", "\"triggers\"", "\"refusal_code\""] {
        if !transactions.contains(part) {
            return Err(format!("the transactions table has no {part}: {transactions}"));
        }
    }
    let paths = <PathRow as Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["CREATE TABLE \"paths\"", "PRIMARY KEY", "FOREIGN KEY", "\"transactions\"", "CHECK"] {
        if !paths.contains(part) {
            return Err(format!("the paths table has no {part}: {paths}"));
        }
    }
    let header = tx.header().insert().map_err(|r| format!("an insert refused: {r:?}"))?.sql().to_owned();
    let rows = tx.rows();
    let first = rows.first().ok_or_else(|| String::from("no path"))?;
    let path = first.insert().map_err(|r| format!("an insert refused: {r:?}"))?.sql().to_owned();
    if header.starts_with("INSERT INTO \"transactions\"") && path.starts_with("INSERT INTO \"paths\"") {
        Ok(())
    } else {
        Err(format!("the inserts are not typed inserts of the two tables: {header} {path}"))
    }
}

#[test]
fn correct_every_refusal_has_its_own_code() -> Result<(), String> {
    let refusals = own("transaction/src/refusal.rs", "Refusal", Refusal::from_number, Refusal::code)?;
    let mut codes: Vec<&str> = refusals.iter().map(|r| r.code()).collect();
    let own = codes.len();
    if codes.iter().any(|c| !c.starts_with("JG5")) {
        return Err(String::from("a refusal of the transaction unit is outside JG500 to JG599"));
    }
    codes.sort_unstable();
    codes.dedup();
    if codes.len() != own {
        return Err(format!("{own} refusals share {} codes", codes.len()));
    }
    let unit = Refusal::Unit(UnitRefusal::IdNotVersion7);
    let passed = Refusal::Record(RecordRefusal::LineOverflow);
    if unit.code() == UnitRefusal::IdNotVersion7.code() && passed.code() == RecordRefusal::LineOverflow.code() {
        Ok(())
    } else {
        Err(String::from("a passed-up refusal shows another code"))
    }
}

#[test]
fn correct_a_cause_names_every_refusal_of_every_unit_and_round_trips_through_its_code() -> Result<(), String> {
    let mut all: Vec<Cause> = own("transaction/src/refusal.rs", "Refusal", Refusal::from_number, Refusal::code)?.iter().map(|r| Cause::Transaction(r.clone())).collect();
    all.extend(own("trigger/src/refusal.rs", "Refusal", TriggerRefusal::from_number, TriggerRefusal::code)?.iter().map(|r| Cause::Trigger(r.clone())));
    all.extend(own("record/src/refusal.rs", "Refusal", RecordRefusal::from_number, RecordRefusal::code)?.iter().map(|r| Cause::Record(r.clone())));
    all.extend(own("base/src/refusal.rs", "Refusal", UnitRefusal::from_number, UnitRefusal::code)?.iter().map(|r| Cause::Unit(r.clone())));
    for cause in all {
        let again = good("its own code", <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number()))?;
        if again != cause {
            return Err(format!("{cause:?} ({}) was read back as {again:?}", cause.code()));
        }
    }
    Ok(())
}

#[test]
fn ssot_the_transactions_table_copies_no_field_of_its_trigger() -> Result<(), String> {
    // founder-rulings.md#state: "4. confirm it. ssot is a must", "9. leave and clean": the agent and the action are the
    // trigger's, read through the trigger the transaction names.
    let transactions = <Header<engine::cause::Cause, base::mark::Lent> as Stored>::table().to_string(PostgresQueryBuilder);
    let names: Vec<String> = <Header<engine::cause::Cause, base::mark::Lent> as Stored>::columns().iter().map(sea_query::Iden::to_string).collect();
    for copied in ["agent_id", "action_id"] {
        if transactions.contains(copied) || names.iter().any(|name| name == copied) {
            return Err(format!("the transactions table copies the trigger's {copied}: {transactions}"));
        }
    }
    Ok(())
}

#[test]
fn connected_every_unit_a_path_names_must_be_known() -> Result<(), String> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let mut named: Vec<Uuid> = Vec::new();
    for path in tx.paths() {
        named.push(path.from());
        named.push(path.to());
    }
    good("every unit known", tx.connected(&named))?;
    let first = named.first().copied().ok_or_else(|| String::from("a sale with no path"))?;
    let missing: Vec<Uuid> = named.iter().filter(|unit| **unit != first).copied().collect();
    want("a unit no start names", tx.connected(&missing), Refusal::PathUnitUnknown)?;
    want("no unit known", tx.connected(&[]), Refusal::PathUnitUnknown)
}

#[test]
fn correct_a_cause_is_the_unit_that_owns_its_code() -> Result<(), String> {
    let passed = [
        (Cause::of_transaction(Refusal::Unit(UnitRefusal::IdNotVersion7)), Cause::Unit(UnitRefusal::IdNotVersion7)),
        (Cause::of_transaction(Refusal::Record(RecordRefusal::LineOverflow)), Cause::Record(RecordRefusal::LineOverflow)),
        (Cause::of_transaction(Refusal::PathUnitUnknown), Cause::Transaction(Refusal::PathUnitUnknown)),
        (Cause::of_record(RecordRefusal::Unit(UnitRefusal::StoredNull)), Cause::Unit(UnitRefusal::StoredNull)),
        (Cause::of_record(RecordRefusal::HoldingBelowZero), Cause::Record(RecordRefusal::HoldingBelowZero)),
    ];
    for (made, wanted) in passed {
        if made != wanted {
            return Err(format!("a cause was {made:?}, not {wanted:?}"));
        }
    }
    Ok(())
}

#[test]
fn correct_a_cause_of_the_declarations_round_trips_through_its_code_and_is_the_unit_that_owns_it() -> Result<(), String> {
    use engine::declaration::refusal::Refusal as DeclarationRefusal;
    for refusal in own("engine/src/declaration/refusal.rs", "Refusal", DeclarationRefusal::from_number, DeclarationRefusal::code)? {
        let cause = Cause::Declaration(refusal.clone());
        let again = good("its own code", <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number()))?;
        if again != cause {
            return Err(format!("{cause:?} ({}) was read back as {again:?}", cause.code()));
        }
        if Cause::of_declaration(refusal.clone().into()) != cause {
            return Err(format!("{refusal:?} is not its own cause"));
        }
    }
    let passed = [
        (Cause::of_declaration(DeclarationRefusal::Unit(UnitRefusal::IdNotVersion7).into()), Cause::Unit(UnitRefusal::IdNotVersion7)),
        (Cause::of_declaration(DeclarationRefusal::Record(RecordRefusal::UnitUnknown).into()), Cause::Record(RecordRefusal::UnitUnknown)),
        (
            Cause::of_declaration(DeclarationRefusal::Record(RecordRefusal::Unit(UnitRefusal::StoredNull)).into()),
            Cause::Unit(UnitRefusal::StoredNull),
        ),
    ];
    for (made, wanted) in passed {
        if made != wanted {
            return Err(format!("a cause was {made:?}, not {wanted:?}"));
        }
    }
    if Cause::Declaration(DeclarationRefusal::AttributeNotDeclared).code() == "JG056"
        && Cause::Declaration(DeclarationRefusal::DeclarationInUse).code() == "JG057"
    {
        Ok(())
    } else {
        Err(String::from("rule 13's two codes are not JG056 and JG057"))
    }
}

#[test]
fn correct_a_cause_of_a_fact_round_trips_through_its_code_and_a_passed_up_refusal_is_the_unit_that_owns_it() -> Result<(), String> {
    use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
    for refusal in own("engine/src/declaration/refusal.rs", "FactRefusal", FactRefusal::from_number, FactRefusal::code)? {
        let cause = Cause::Fact(refusal.clone());
        let again = good("its own code", <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number()))?;
        if again != cause {
            return Err(format!("{cause:?} ({}) was read back as {again:?}", cause.code()));
        }
        if Cause::of_declaration(refusal.clone()) != cause {
            return Err(format!("{refusal:?} is not its own cause"));
        }
    }
    let passed = [
        (FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch), Cause::Declaration(DeclarationRefusal::ValueTypeMismatch)),
        (FactRefusal::Declaration(DeclarationRefusal::Unit(UnitRefusal::IdNotVersion7)), Cause::Unit(UnitRefusal::IdNotVersion7)),
        (FactRefusal::Declaration(DeclarationRefusal::Unit(base::refusal::Refusal::TextTooLong)), Cause::Unit(base::refusal::Refusal::TextTooLong)),
    ];
    for (refusal, wanted) in passed {
        if Cause::of_declaration(refusal.clone()) != wanted {
            return Err(format!("{refusal:?} was not the cause {wanted:?}"));
        }
    }
    if Cause::Unit(base::refusal::Refusal::FactTypeUnknown).code() == "JG317" && Cause::Fact(FactRefusal::FactNotAllowed).code() == "JG084" {
        Ok(())
    } else {
        Err(String::from("the fact refusals are not JG317 and JG084"))
    }
}

#[test]
fn audited_each_way_a_stored_outcome_can_be_wrong_is_refused_by_its_own_code() -> Result<(), String> {
    let w = World::new()?;
    let applied = sale(&w)?;
    let refused = good("a refusal", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, Cause::Unit(UnitRefusal::IdMalformed), base::fact::Facts::None))?;
    // The outcome is the refusal's presence: a stored outcome has one way to be wrong, a number no refusal's code has.
    let read_with = |tx: &Transaction<engine::cause::Cause, base::mark::Lent>, code: Option<Cell>| -> Result<Result<Outcome<engine::cause::Cause>, Refusal>, String> {
        let mut row = Row::<Strict>::of(tx.header())?;
        if let Some(cell) = code {
            row.replace("refusal_code", cell)?;
        }
        Ok(Header::<engine::cause::Cause, base::mark::Read>::read(&row).map(|header| header.outcome()))
    };
    want("a refused one that names a number no refusal has", read_with(&refused, Some(Cell::Int(999)))?, Refusal::CauseNumberUnknown)?;
    good("the refusal as stored", read_with(&refused, None)?).map(|_ok| ())?;
    good("the applied as stored", read_with(&applied, None)?).map(|_ok| ())
}

/// A fact checked against a declaration of text of letters and spaces, 1 to 20 long, under `attribute`.
fn text_fact(attribute: &str, text: &str) -> Result<engine::declaration::fact::CheckedFact, String> {
    use engine::declaration::fact::{Class, FactDeclaration, StatedLimits};
    use base::fact::FactValue;
    let limits = StatedLimits::text(1, 20, engine::declaration::format::of([Class::Letter, Class::Space]).map_err(|r| format!("a format refused: {r:?}"))?);
    let declared = FactDeclaration::parse(attribute, &limits).map_err(|r| format!("a declaration refused: {r:?}"))?;
    declared.check(&FactValue::text(text).map_err(|r| format!("{r:?}"))?).map_err(|r| format!("a fact refused: {r:?}"))
}

/// The facts of a transaction, each added in the order given.
fn given(facts: Vec<engine::declaration::fact::CheckedFact>) -> base::fact::Facts {
    facts.into_iter().map(base::fact::Fact::from).fold(base::fact::Facts::None, base::fact::Facts::with)
}

/// A fact of number type, 0 to 100, under `attribute`.
fn number_fact(attribute: &str, number: i64) -> Result<engine::declaration::fact::CheckedFact, String> {
    use engine::declaration::fact::{FactDeclaration, StatedLimits};
    use base::fact::FactValue;
    let limits = StatedLimits::number(0, 100);
    let declared = FactDeclaration::parse(attribute, &limits).map_err(|r| format!("a declaration refused: {r:?}"))?;
    declared.check(&FactValue::number(number)).map_err(|r| format!("a fact refused: {r:?}"))
}

#[test]
fn correct_a_transaction_holds_its_checked_facts_in_attribute_order_each_attribute_once_a_refusal_too() -> Result<(), String> {
    let w = World::new()?;
    let (first, second) = (id::issue().to_string(), id::issue().to_string());
    let facts = vec![number_fact(&second, 7)?, text_fact(&first, "paid in cash")?];
    let tx = good("a sale with two facts", Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&w.trigger), new_id(), "sold", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, transaction::changes::Changes::of(w.pay(5)?, given(facts.clone()), record::effect::Effect::Changes, transaction::changes::Asked::none()).map_err(|r| format!("{r:?}"))?))?;
    let held: Vec<String> = tx.facts().iter().map(|fact| fact.attribute().to_string()).collect();
    let mut wanted = vec![first.clone(), second.clone()];
    wanted.sort();
    if held != wanted {
        return Err(format!("the facts are held as {held:?}, want {wanted:?}"));
    }
    if tx.fact_rows().len() != 2 || tx.fact_rows().iter().any(|row| row.transaction() != tx.header().id() || row.wall() != w.wall) {
        return Err(String::from("the fact rows do not name their transaction and wall"));
    }
    let twice = vec![text_fact(&first, "paid")?, text_fact(&first, "paid in cash")?];
    want("one attribute twice", Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&w.trigger), new_id(), "sold", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, transaction::changes::Changes::of(w.pay(5)?, given(twice), record::effect::Effect::Changes, transaction::changes::Asked::none()).map_err(|r| format!("{r:?}"))?), Refusal::FactAttributeRepeated)?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let refused = good("a refusal with its facts", Transaction::<engine::cause::Cause, _>::refused(transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, cause.clone(),given(facts)))?;
    if refused.facts().len() == 2 && refused.paths().is_empty() { Ok(()) } else { Err(String::from("a refusal lost its facts or moved value")) }
}

#[test]
fn deterministic_a_changed_fact_changes_the_leaf_and_the_order_facts_are_given_in_does_not() -> Result<(), String> {
    let w = World::new()?;
    let id = new_id();
    let (first, second) = (id::issue().to_string(), id::issue().to_string());
    let leaf = |facts| -> Result<[u8; 32], String> { Ok(good("a transaction", Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&w.trigger), id, "sold", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, transaction::changes::Changes::of(w.pay(5)?, given(facts), record::effect::Effect::Changes, transaction::changes::Asked::none()).map_err(|r| format!("{r:?}"))?))?.leaf()) };
    let one = leaf(vec![text_fact(&first, "cash")?, number_fact(&second, 7)?])?;
    let swapped = leaf(vec![number_fact(&second, 7)?, text_fact(&first, "cash")?])?;
    if one != swapped {
        return Err(String::from("the order facts were given in changed the leaf"));
    }
    let changed = [
        ("a text value", leaf(vec![text_fact(&first, "card")?, number_fact(&second, 7)?])?),
        ("a number value", leaf(vec![text_fact(&first, "cash")?, number_fact(&second, 8)?])?),
        ("a fact left out", leaf(vec![text_fact(&first, "cash")?])?),
        ("no facts", leaf(Vec::new())?),
        ("another attribute", leaf(vec![text_fact(&id::issue().to_string(), "cash")?, number_fact(&second, 7)?])?),
    ];
    for (what, other) in changed {
        if other == one {
            return Err(format!("{what} did not change the leaf"));
        }
    }
    Ok(())
}

/// A transaction read back from its header row, its path rows and its fact rows.
fn assembled_with_facts(trigger: &Proven, header: &Row, paths: &[Row], facts: &[Row]) -> Result<Result<Transaction<engine::cause::Cause, base::mark::Read>, Refusal>, String> {
    use transaction::fact::Row as FactRow;
    let header = match Header::<engine::cause::Cause, base::mark::Read>::read(header) {
        Ok(header) => header,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let mut path_rows = Vec::new();
    for row in paths {
        match PathRow::<base::mark::Read>::read(row) {
            Ok(held) => path_rows.push(held.into_path()),
            Err(refusal) => return Ok(Err(refusal)),
        }
    }
    let mut fact_rows = Vec::new();
    for row in facts {
        match FactRow::<base::mark::Read>::read(row) {
            Ok(held) => fact_rows.push(held.into_fact()),
            Err(refusal) => return Ok(Err(refusal)),
        }
    }
    Ok(Transaction::<engine::cause::Cause, _>::assemble(header, transaction::Trigged::by(trigger), path_rows, fact_rows))
}

#[test]
fn audited_stored_facts_are_read_back_as_the_same_transaction_and_a_changed_or_missing_fact_row_is_refused() -> Result<(), String> {
    let w = World::new()?;
    let (first, second) = (id::issue().to_string(), id::issue().to_string());
    let facts = vec![text_fact(&first, "cash")?, number_fact(&second, 7)?];
    let tx = good("a sale with facts", Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&w.trigger), new_id(), "sold", at(7)?, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, transaction::changes::Changes::of(w.pay(5)?, given(facts), record::effect::Effect::Changes, transaction::changes::Asked::none()).map_err(|r| format!("{r:?}"))?))?;
    let (header_row, path_rows) = stored(&tx)?;
    let fact_rows = || tx.fact_rows().iter().map(Row::of).collect::<Result<Vec<Row>, String>>();
    let mut backwards = fact_rows()?;
    backwards.reverse();
    let again = good("its own rows in any order", assembled_with_facts(&w.trigger, &header_row, &path_rows, &backwards)?)?;
    if again != tx.kept() {
        return Err(String::from("the assembled transaction is not the stored one"));
    }
    let number = Cell::Int(base::fact::FactType::Number.number());
    let mut changed = fact_rows()?;
    changed.iter_mut().find(|row| matches!(row.named("fact_type"), Ok(cell) if *cell == number)).ok_or("no number fact")?.replace("value", Cell::Bytes(8_i64.to_be_bytes().to_vec()))?;
    want("a fact's value changed", assembled_with_facts(&w.trigger, &header_row, &path_rows, &changed)?, Refusal::LeafMismatch)?;
    let mut missing = fact_rows()?;
    let _gone = missing.pop();
    want("a fact row missing", assembled_with_facts(&w.trigger, &header_row, &path_rows, &missing)?, Refusal::LeafMismatch)?;
    want("no fact rows", assembled_with_facts(&w.trigger, &header_row, &path_rows, &[])?, Refusal::LeafMismatch)?;
    let mut unknown = fact_rows()?;
    unknown.first_mut().ok_or("no first fact")?.replace("fact_type", Cell::Int(99))?;
    want("a type no fact has", assembled_with_facts(&w.trigger, &header_row, &path_rows, &unknown)?, Refusal::Unit(base::refusal::Refusal::FactTypeUnknown))?;
    let mut short = fact_rows()?;
    short.iter_mut().find(|row| matches!(row.named("fact_type"), Ok(cell) if *cell == number)).ok_or("no number fact")?.replace("value", Cell::Bytes(vec![7]))?;
    want("a number of one byte", assembled_with_facts(&w.trigger, &header_row, &path_rows, &short)?, Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength))
}

#[test]
fn connected_the_transaction_facts_table_is_keyed_by_attribute_and_references_its_transaction() -> Result<(), String> {
    use transaction::fact::Row as FactRow;
    let table = <FactRow as Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["CREATE TABLE \"transaction_facts\"", "PRIMARY KEY", "\"attribute_id\"", "FOREIGN KEY", "REFERENCES \"transactions\"", "CHECK"] {
        if !table.contains(part) {
            return Err(format!("the transaction facts table has no {part}: {table}"));
        }
    }
    Ok(())
}
