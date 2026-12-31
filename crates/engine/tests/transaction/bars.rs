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
use support::failure::Failure;
use support::row::{good, want, Row, Strict};

/// The refusals of the `coded!` table of `table` in `file` (under crates/), read from the source and back through the table
/// (ban 19: no atom holds a list of its refusals).
fn own<R: std::fmt::Debug>(file: &str, table: &str, read: impl Fn(i64) -> Result<R, base::refusal::Refusal>, code: impl Fn(&R) -> &'static str) -> Result<Vec<R>, Failure> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file);
    ban::table(&source, table, |text| -> Result<R, Failure> { Ok(read(base::code_number(text)?)?) }, code)
}

fn amount(minor: i64) -> Result<i64, Failure> {
    good("an amount", base::amount::parse_minor(minor).map_err(Refusal::Unit))
}

/// The trigger a transaction names: signed by its origin and proven, with the wall, agent and action given.
fn trigger_of(wall: Uuid, agent: Uuid, action: Uuid) -> Result<Proven, Failure> {
    let origin = id::issue();
    let key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[3_u8; 32])?;
    let payload = Domain::Action.leaf(&[Field::Text("pay".into())])?;
    let claim = Claim::new(&key, |named| match named { Named::Wall => wall, Named::Id => id::issue(), Named::Agent => agent, Named::Action => action }, payload, trigger::claim::Custom::Absent)?;
    let received = claim.sign(&key)?;
    Ok(received.verify(&fixture::keys::keys(wall, &[HeldKey::new(key.public(), at(1)?, KeyEnd::Open)?])?, at(2)?, base::fact::Facts::None)?)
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
    fn new() -> Result<Self, Failure> {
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

    fn pay(&self, minor: i64) -> Result<Vec<Move>, Failure> {
        let opposite = minor.checked_neg().ok_or_else(|| Failure::overflow("the opposite of an amount"))?;
        Ok(vec![
            Move::declared(self.money, amount(minor)?, self.shop, self.till)?,
            Move::declared(self.money, amount(opposite)?, self.till, self.shop)?,
        ])
    }

    fn goods_moved(&self, minor: i64) -> Result<Vec<Move>, Failure> {
        let opposite = minor.checked_neg().ok_or_else(|| Failure::overflow("the opposite of an amount"))?;
        Ok(vec![
            Move::declared(self.goods, amount(minor)?, self.shelf, self.till)?,
            Move::declared(self.goods, amount(opposite)?, self.till, self.shelf)?,
        ])
    }

    /// A sale: 500 of money and 3 of goods, four paths.
    fn sale(&self) -> Result<Vec<Move>, Failure> {
        let mut moves = self.pay(500)?;
        moves.extend(self.goods_moved(3)?);
        Ok(moves)
    }

    fn apply(&self, id: Uuid, reason: &str, at_time: i64, moves: Vec<Move>) -> Result<Transaction<Cause, base::mark::Lent>, Refusal> {
        let time = time::parse(at_time).map_err(Refusal::Unit)?;
        Transaction::<Cause, _>::applied(&transaction::Trigged::by(&self.trigger), id, reason, time, record::start::Under::of("Transaction", 1).map_err(Refusal::from)?, transaction::changes::Changes::of(moves, base::fact::Facts::None, record::effect::Effect::Changes, &transaction::changes::Asked::none())?)
    }
}

fn new_id() -> Uuid {
    id::issue()
}

#[test]
fn correct_an_applied_transaction_takes_its_wall_from_its_trigger_and_numbers_its_lines_from_1() -> Result<(), Failure> {
    let w = World::new()?;
    let tx = good("a balanced transaction", w.apply(new_id(), "sold a part", 7, w.sale()?))?;
    let h = tx.header();
    if h.wall() != w.wall || h.trigger() != w.trigger.id() {
        return Err(Failure::unequal("the wall and the trigger the transaction names", &(w.wall, w.trigger.id()), &(h.wall(), h.trigger())));
    }
    if h.time() != 7 || h.reason() != "sold a part" || h.outcome() != Outcome::<Cause>::Applied {
        return Err(Failure::unequal("the time, the reason and the outcome of the transaction", &(7, "sold a part", Outcome::<Cause>::Applied), &(h.time(), h.reason(), h.outcome())));
    }
    let lines: Vec<i64> = tx.paths().iter().map(record::path::Path::line).collect();
    if lines != [1, 2, 3, 4] {
        return Err(Failure::unequal("the numbers of the lines", &[1, 2, 3, 4], &lines));
    }
    good("its header agrees with its trigger", h.agrees_with({ let t = &w.trigger; t.wall() }, { let t = &w.trigger; t.id() }))
}

#[test]
fn correct_each_measure_nets_to_zero_by_the_path_itself_and_a_single_path_is_applied() -> Result<(), Failure> {
    let w = World::new()?;
    // A path lowers the unit it leaves and raises the unit it reaches by one amount (design.md, section 5), so a path alone is a
    // transfer, and two measures never net against each other.
    let one = vec![Move::declared(w.money, amount(5)?, w.shop, w.till)?];
    let alone = good("one path alone", w.apply(new_id(), "sold", 7, one))?;
    let nets = good("its nets", alone.nets())?;
    if nets.of_unit(w.shop) != [(w.money, -5)] || nets.of_unit(w.till) != [(w.money, 5)] || nets.units().len() != 2 {
        return Err(Failure::unequal("the nets of one path of 5: the shop, the till and the count of units", &([(w.money, -5)], [(w.money, 5)], 2), &nets));
    }
    let mut moves = w.pay(500)?;
    moves.push(Move::declared(w.goods, amount(3)?, w.shelf, w.till)?);
    moves.push(Move::declared(w.goods, amount(-2)?, w.till, w.shelf)?);
    let short = good("goods of 3 and 2 in the same direction", w.apply(new_id(), "sold", 7, moves))?;
    let nets = good("its nets", short.nets())?;
    if nets.of_unit(w.shelf) != [(w.goods, -5)] || nets.of_unit(w.till).len() != 2 {
        return Err(Failure::unequal("the nets of goods of 3 and -2 along one way, beside the money: the shelf, and the count of the till's measures", &([(w.goods, -5)], 2), &nets));
    }
    let across = vec![Move::declared(w.money, amount(5)?, w.shop, w.till)?, Move::declared(w.goods, amount(-5)?, w.till, w.shop)?];
    let two = good("a path in each of two measures", w.apply(new_id(), "sold", 7, across))?;
    let nets = good("its nets", two.nets())?;
    if nets.of_unit(w.shop) != [(w.goods, -5), (w.money, -5)] && nets.of_unit(w.shop) != [(w.money, -5), (w.goods, -5)] {
        return Err(Failure::unequal("the nets of the shop, one a measure, in either order", &[(w.goods, -5), (w.money, -5)], &nets));
    }
    good("a sale", w.apply(new_id(), "sold", 7, w.sale()?)).map(|_ok| ())
}

#[test]
fn correct_a_move_of_the_smallest_amount_is_refused_where_it_is_made_and_the_largest_is_made() -> Result<(), Failure> {
    let w = World::new()?;
    // A move's amount goes through the one parser of an amount where the move is made, as its stored row is read back
    // (`Path::stored`): the record never holds a path whose row it would refuse to read.
    want(
        "a move of the smallest amount",
        Move::declared(w.money, i64::MIN, w.shop, w.till).map_err(Refusal::from),
        &Refusal::Unit(UnitRefusal::AmountOutOfRange),
    )?;
    let largest = good("a move of the largest amount", Move::declared(w.money, i64::MAX, w.shop, w.till).map_err(Refusal::from))?;
    if largest.amount() == i64::MAX { Ok(()) } else { Err(Failure::unequal("the largest amount as made", &i64::MAX, &largest.amount())) }
}

#[test]
fn correct_a_net_past_64_bits_is_exact_in_the_nets_and_refused_when_its_holding_is_made_and_the_smallest_amount_is_refused() -> Result<(), Failure> {
    let w = World::new()?;
    want("the smallest amount cannot be negated", base::amount::parse_minor(i64::MIN).map_err(Refusal::Unit), &Refusal::Unit(base::refusal::Refusal::AmountOutOfRange))?;
    let max = amount(i64::MAX)?;
    let negative = amount(-i64::MAX)?;
    let sides = std::collections::BTreeMap::from([
        (w.shop, record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Allowed)),
        (w.till, record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Allowed)),
    ]);
    let holdings_of = |tx: &Transaction<Cause, base::mark::Lent>| -> Result<Result<record::value::Holdings, RecordRefusal>, Failure> {
        let nets = tx.nets()?;
        Ok(record::value::Holdings::of(&nets, &sides, &std::collections::BTreeMap::new(), &mut record::line::Lines::begin()))
    };
    // The nets are 128 bits (design.md, section 5): two of the largest amounts to one unit are exact there, and the transaction
    // unit refuses nothing; the holding made from the net is refused, since a balance is 64 bits (JG301).
    let up = vec![Move::declared(w.money, max, w.shop, w.till)?, Move::declared(w.money, max, w.shop, w.till)?];
    let two_largest = good("two largest amounts", w.apply(new_id(), "x", 7, up))?;
    let nets = good("its nets", two_largest.nets())?;
    if nets.of_unit(w.till) != [(w.money, 2 * i128::from(i64::MAX))] {
        return Err(Failure::unequal("the net of two largest amounts to one unit", &[(w.money, 2 * i128::from(i64::MAX))], &nets));
    }
    let past = holdings_of(&two_largest)?;
    if past != Err(RecordRefusal::AmountOverflow) {
        return Err(Failure::unrefused(&RecordRefusal::AmountOverflow, &past).within("the holding of a net past 64 bits"));
    }
    let down = vec![Move::declared(w.money, negative, w.till, w.shop)?, Move::declared(w.money, negative, w.till, w.shop)?];
    let two_smallest = good("two smallest amounts", w.apply(new_id(), "x", 7, down))?;
    let below = holdings_of(&two_smallest)?;
    if below != Err(RecordRefusal::AmountOverflow) {
        return Err(Failure::unrefused(&RecordRefusal::AmountOverflow, &below).within("the holding of a net below 64 bits"));
    }
    // Beside them: a net that fits, the largest amount alone, makes its holdings.
    let exact = vec![Move::declared(w.money, max, w.shop, w.till)?];
    let balanced = good("the largest amount and its opposite", w.apply(new_id(), "x", 7, exact))?;
    let held = holdings_of(&balanced)??;
    if held.by_unit().count() != 2 {
        return Err(Failure::unequal("the holdings the largest amount moved changes", "one of each of two units", &held));
    }
    Ok(())
}

#[test]
fn correct_a_blank_reason_is_refused_by_the_one_list_of_white_space_the_trigger_shares() -> Result<(), Failure> {
    let w = World::new()?;
    for blank in ["", " ", "\t\n", "\u{3000}", "\u{00A0}\u{2009}"] {
        want(blank, w.apply(new_id(), blank, 7, w.pay(5)?), &Refusal::ReasonBlank)?;
        if !base::blank::is_blank(blank) {
            return Err(Failure::unequal("a blank reason by the trigger's list", "blank", blank));
        }
    }
    let kept = good("a reason with white space inside", w.apply(new_id(), " paid in full ", 7, w.pay(5)?))?;
    if kept.header().reason() == " paid in full " { Ok(()) } else { Err(Failure::unequal("the reason as its parser keeps it", " paid in full ", kept.header().reason())) }
}

#[test]
fn correct_a_refused_transaction_moves_nothing_and_a_refused_one_with_paths_is_refused() -> Result<(), Failure> {
    let w = World::new()?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let time = at(7)?;
    let tx = good("a refusal with none", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "refused", time, record::start::Under::of("Transaction", 1)?, cause.clone(),base::fact::Facts::None))?;
    if !tx.paths().is_empty() || tx.header().outcome() != Outcome::<Cause>::Refused(cause.clone()) {
        return Err(Failure::unequal("the paths and the outcome of a refused transaction", &([(); 0], Outcome::<Cause>::Refused(cause)), &(tx.paths(), tx.header().outcome())));
    }
    let row = Row::<Strict>::of(tx.header())?;
    let want_cause = Cell::Int(Refusal::PathUnitUnknown.number());
    let stated = row.named("refusal_code")?;
    if stated != &want_cause {
        return Err(Failure::unequal("the number of its refusal a refused transaction stores", &want_cause, stated));
    }
    let applied = good("an applied one", w.apply(new_id(), "sold", 7, w.pay(5)?))?;
    let applied_row = Row::<Strict>::of(applied.header())?;
    let stated = applied_row.named("refusal_code")?;
    if stated != &Cell::Absent(Kind::Int) {
        return Err(Failure::unequal("the refusal an applied transaction states", &Cell::Absent(Kind::Int), stated));
    }
    Ok(())
}

#[test]
fn connected_a_header_that_names_another_agent_action_wall_or_trigger_than_its_own_is_refused() -> Result<(), Failure> {
    let w = World::new()?;
    let tx = good("a transaction", w.apply(new_id(), "sold", 7, w.pay(5)?))?;
    let swapped_agent = trigger_of(w.wall, id::issue(), w.action)?;
    want("another agent", tx.header().agrees_with({ let t = &swapped_agent; t.wall() }, { let t = &swapped_agent; t.id() }), &Refusal::TriggerDisagrees)?;
    let swapped_action = trigger_of(w.wall, w.agent, id::issue())?;
    want("another action", tx.header().agrees_with({ let t = &swapped_action; t.wall() }, { let t = &swapped_action; t.id() }), &Refusal::TriggerDisagrees)?;
    let other_wall = trigger_of(id::issue(), w.agent, w.action)?;
    want("another wall", tx.header().agrees_with({ let t = &other_wall; t.wall() }, { let t = &other_wall; t.id() }), &Refusal::TriggerDisagrees)?;
    want("another trigger", tx.header().agrees_with({ let t = &trigger_of(w.wall, w.agent, w.action)?; t.wall() }, { let t = &trigger_of(w.wall, w.agent, w.action)?; t.id() }), &Refusal::TriggerDisagrees)
}

#[test]
fn deterministic_the_same_inputs_give_the_same_leaf_and_any_changed_field_changes_it() -> Result<(), Failure> {
    let w = World::new()?;
    let id = new_id();
    let leaf = |tx: Result<Transaction<Cause, base::mark::Lent>, Refusal>| good("a transaction", tx).map(|t| t.leaf());
    let on = |trigger: &Proven, id: Uuid, reason: &str, time: i64, outcome: Outcome<Cause>, moves: Vec<Move>| {
        let time = time::parse(time).map_err(Refusal::Unit)?;
        match outcome {
            Outcome::<Cause>::Applied => Transaction::<Cause, _>::applied(&transaction::Trigged::by(trigger), id, reason, time, record::start::Under::of("Transaction", 1).map_err(Refusal::from)?, transaction::changes::Changes::of(moves, base::fact::Facts::None, record::effect::Effect::Changes, &transaction::changes::Asked::none())?),
            Outcome::<Cause>::Refused(cause) => Transaction::<Cause, _>::refused(&transaction::Trigged::by(trigger), id, reason, time, record::start::Under::of("Transaction", 1).map_err(Refusal::from)?, cause, base::fact::Facts::None),
        }
    };
    let one = leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?;
    let repeated = leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?;
    if one != repeated {
        return Err(Failure::unequal("the leaf of the same inputs", &one, &repeated));
    }
    let mut reordered = w.sale()?;
    reordered.reverse();
    let mut added = w.sale()?;
    added.extend(w.pay(1)?);
    let mut other_unit = w.pay(500)?;
    other_unit.push(Move::declared(w.goods, amount(3)?, w.shelf, w.shop)?);
    other_unit.push(Move::declared(w.goods, amount(-3)?, w.shop, w.shelf)?);
    let mut other_measure = w.pay(500)?;
    let another = measure::issue();
    other_measure.push(Move::declared(another, amount(3)?, w.shelf, w.till)?);
    other_measure.push(Move::declared(another, amount(-3)?, w.till, w.shelf)?);
    let mut other_amount = w.pay(501)?;
    other_amount.extend(w.goods_moved(3)?);
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let other = Cause::Record(RecordRefusal::AmountOverflow);
    let variants = [
        ("transaction id", leaf(on(&w.trigger, new_id(), "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?),
        ("trigger", leaf(on(&trigger_of(w.wall, w.agent, w.action)?, id, "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?),
        ("agent", leaf(on(&trigger_of(w.wall, id::issue(), w.action)?, id, "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?),
        ("action", leaf(on(&trigger_of(w.wall, w.agent, id::issue())?, id, "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?),
        ("wall", leaf(on(&trigger_of(id::issue(), w.agent, w.action)?, id, "sold", 7, Outcome::<Cause>::Applied, w.sale()?))?),
        ("reason", leaf(on(&w.trigger, id, "sold it", 7, Outcome::<Cause>::Applied, w.sale()?))?),
        ("time", leaf(on(&w.trigger, id, "sold", 8, Outcome::<Cause>::Applied, w.sale()?))?),
        ("outcome", leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Refused(cause.clone()), Vec::new()))?),
        ("order of paths", leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, reordered))?),
        ("an added pair of paths", leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, added))?),
        ("a unit of a path", leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, other_unit))?),
        ("a measure of a path", leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, other_measure))?),
        ("an amount of a path", leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Applied, other_amount))?),
    ];
    for (name, changed) in variants {
        if changed == one {
            return Err(Failure::unequal("the leaf of a changed field", "another leaf", &changed).within(name));
        }
    }
    let refused = leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Refused(cause.clone()), Vec::new()))?;
    let again = leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Refused(cause.clone()), Vec::new()))?;
    let another_cause = leaf(on(&w.trigger, id, "sold", 7, Outcome::<Cause>::Refused(other), Vec::new()))?;
    if refused == again && refused != another_cause {
        Ok(())
    } else {
        Err(Failure::unequal("the leaf of the same refusal, then of another cause", &(refused, "another leaf"), &(again, another_cause)))
    }
}

/// The rows the engine would read back for one transaction: its header row and its path rows.
fn stored(tx: &Transaction<Cause, base::mark::Lent>) -> Result<(Row, Vec<Row>), Failure> {
    let paths = tx.rows().iter().map(Row::of).collect::<Result<Vec<Row>, Failure>>()?;
    Ok((Row::<Strict>::of(tx.header())?, paths))
}

/// The rows read back and assembled: a stored value the unit's parser refuses is refused when it is read, by its own
/// variant, and a refusal across rows is refused when they are assembled.
fn assembled(trigger: &Proven, header: &Row, paths: &[Row]) -> Result<Transaction<Cause, base::mark::Read>, Refusal> {
    match Header::<Cause, base::mark::Read>::read(header) {
        Err(refusal) => Err(refusal),
        Ok(header) => {
            let mut rows = Vec::new();
            for row in paths {
                match PathRow::<base::mark::Read>::read(row) {
                    Ok(held) if held.transaction() == header.id() && held.wall() == header.wall() => rows.push(held.into_path()),
                    Ok(_another_transactions_row) => {}
                    Err(refusal) => return Err(refusal),
                }
            }
            Transaction::<Cause, _>::assemble(header, &transaction::Trigged::by(trigger), rows, Vec::new())
        }
    }
}

fn sale(w: &World) -> Result<Transaction<Cause, base::mark::Lent>, Failure> {
    good("a transaction", w.apply(new_id(), "sold", 7, w.sale()?))
}

#[test]
fn audited_a_stored_transaction_is_assembled_from_its_rows_in_any_order_and_missing_or_doubled_rows_are_refused() -> Result<(), Failure> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let (header_row, mut path_rows) = stored(&tx)?;
    let own = good("its own rows", assembled(&w.trigger, &header_row, &path_rows))?;
    if own != tx.kept() {
        return Err(Failure::unequal("the transaction assembled from its own rows", &tx.kept(), &own));
    }
    path_rows.reverse();
    let backwards = good("rows in any order", assembled(&w.trigger, &header_row, &path_rows))?;
    if backwards != tx.kept() {
        return Err(Failure::unequal("the transaction assembled from its rows in another order", &tx.kept(), &backwards));
    }
    let (_h, rows) = stored(&tx)?;
    let first_two: Vec<Row> = rows.into_iter().take(2).collect();
    want("the last two rows missing", assembled(&w.trigger, &header_row, &first_two), &Refusal::LeafMismatch)?;
    let (_h, rows) = stored(&tx)?;
    let first_three: Vec<Row> = rows.into_iter().take(3).collect();
    want("the last row missing", assembled(&w.trigger, &header_row, &first_three), &Refusal::LeafMismatch)?;
    let (_h, rows) = stored(&tx)?;
    let (_h, again) = stored(&tx)?;
    let first = again.into_iter().take(1).collect::<Vec<Row>>();
    let doubled: Vec<Row> = rows.into_iter().chain(first).collect();
    want("a line twice", assembled(&w.trigger, &header_row, &doubled), &Refusal::LineOutOfOrder)
}

#[test]
fn audited_a_changed_stored_row_is_refused_by_the_check_that_sees_it() -> Result<(), Failure> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let (header_row, _paths) = stored(&tx)?;
    let with_path_changed = |column: &str, cell: Cell, which: usize| -> Result<Result<Transaction<Cause, base::mark::Read>, Refusal>, Failure> {
        let (_h, mut rows) = stored(&tx)?;
        rows.get_mut(which).ok_or_else(|| Failure::missing("path at this place", &which))?.replace(column, cell)?;
        Ok(assembled(&w.trigger, &header_row, &rows))
    };
    want("a unit changed, still balanced", with_path_changed("from_unit_id", Cell::Id(id::issue()), 0)?, &Refusal::LeafMismatch)?;
    want("an amount changed", with_path_changed("amount", Cell::Int(501), 0)?, &Refusal::LeafMismatch)?;
    want("the smallest amount", with_path_changed("amount", Cell::Int(i64::MIN), 0)?, &Refusal::Unit(base::refusal::Refusal::AmountOutOfRange))?;
    want("line 0", with_path_changed("line", Cell::Int(0), 0)?, &Refusal::Record(RecordRefusal::LineBelowOne))?;
    want("a line skipped", with_path_changed("line", Cell::Int(9), 3)?, &Refusal::LineOutOfOrder)?;
    want("a path of another transaction is no row of this one", with_path_changed("transaction_id", Cell::Id(id::issue()), 1)?, &Refusal::LineOutOfOrder)?;
    let (_h, paths) = stored(&tx)?;
    let mut changed = Row::<Strict>::of(tx.header())?;
    changed.replace("reason", Cell::Text(String::from("another reason")))?;
    want("a reason changed", assembled(&w.trigger, &changed, &paths), &Refusal::LeafMismatch)?;
    let mut blank = Row::<Strict>::of(tx.header())?;
    blank.replace("reason", Cell::Text(String::from(" ")))?;
    want("a stored blank reason", assembled(&w.trigger, &blank, &paths), &Refusal::ReasonBlank)
}

#[test]
fn audited_a_refused_header_with_stored_paths_is_refused() -> Result<(), Failure> {
    let w = World::new()?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let refused = good("a refusal", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1)?, cause.clone(),base::fact::Facts::None))?;
    let applied = sale(&w)?;
    let (_h, mut paths) = stored(&applied)?;
    for row in &mut paths {
        row.replace("transaction_id", Cell::Id(refused.header().id()))?;
    }
    let (header_row, _none) = stored(&refused)?;
    want("rows under a refused header", assembled(&w.trigger, &header_row, &paths), &Refusal::RefusedMovesValue)
}

#[test]
fn audited_a_stored_cause_is_read_back_as_the_same_cause() -> Result<(), Failure> {
    let w = World::new()?;
    let causes = [
        Cause::Unit(UnitRefusal::IdNotVersion7),
        Cause::Trigger(TriggerRefusal::ProofDoesNotMatch),
        Cause::Record(RecordRefusal::AmountOverflow),
    ];
    for cause in causes {
        let tx = good("a refusal", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1)?, cause.clone(),base::fact::Facts::None))?;
        let (header_row, _none) = stored(&tx)?;
        let again = good("its own rows", assembled(&w.trigger, &header_row, &[]))?;
        if again.header().outcome() != Outcome::<Cause>::Refused(cause.clone()) || again != tx.kept() {
            return Err(Failure::unequal("the refused transaction read back", &tx.kept(), &again).within(&cause));
        }
    }
    let tx = good("a refusal", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1)?, Cause::Unit(UnitRefusal::IdMalformed), base::fact::Facts::None))?;
    let (mut header_row, _none) = stored(&tx)?;
    header_row.replace("refusal_code", Cell::Int(999))?;
    match Header::<Cause, base::mark::Read>::read(&header_row) {
        Err(Refusal::CauseNumberUnknown) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::CauseNumberUnknown, &other).within("a stored number no refusal holds")),
    }
}

#[test]
fn correct_a_refusal_built_as_refused_carries_no_path_and_its_reason_is_held() -> Result<(), Failure> {
    let w = World::new()?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let made = good("a refusal built as refused", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1)?, cause.clone(),base::fact::Facts::None))?;
    if !made.paths().is_empty() || made.header().outcome() != Outcome::<Cause>::Refused(cause.clone()) {
        return Err(Failure::unequal("the paths and the outcome of a refusal built as refused", &([(); 0], Outcome::<Cause>::Refused(cause)), &(made.paths(), made.header().outcome())));
    }
    want("a blank reason on a refusal", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), " ", at(7)?, record::start::Under::of("Transaction", 1)?, cause.clone(),base::fact::Facts::None), &Refusal::ReasonBlank)
}

#[test]
fn connected_the_tables_are_typed_with_keys_a_trigger_reference_and_line_checks() -> Result<(), Failure> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let transactions = <Header<Cause, base::mark::Lent> as Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["CREATE TABLE \"transactions\"", "PRIMARY KEY", "FOREIGN KEY", "\"triggers\"", "\"refusal_code\""] {
        if !transactions.contains(part) {
            return Err(Failure::missing("part of the transactions table", &transactions).within(part));
        }
    }
    let paths = <PathRow<'_> as Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["CREATE TABLE \"paths\"", "PRIMARY KEY", "FOREIGN KEY", "\"transactions\"", "CHECK"] {
        if !paths.contains(part) {
            return Err(Failure::missing("part of the paths table", &paths).within(part));
        }
    }
    let header = tx.header().insert()?.sql().to_owned();
    let rows = tx.rows();
    let first = rows.first().ok_or_else(|| Failure::missing("path of a sale", &tx))?;
    let path = first.insert()?.sql().to_owned();
    if header.starts_with("INSERT INTO \"transactions\"") && path.starts_with("INSERT INTO \"paths\"") {
        Ok(())
    } else {
        Err(Failure::unequal("the statements of a header and of a path", "the typed statement of each one's table", &(&header, &path)))
    }
}

#[test]
fn correct_every_refusal_has_its_own_code() -> Result<(), Failure> {
    let refusals = own("transaction/src/refusal.rs", "Refusal", Refusal::from_number, Refusal::code)?;
    let mut codes: Vec<&str> = refusals.iter().map(Refusal::code).collect();
    let own = codes.len();
    if codes.iter().any(|c| !c.starts_with("JG5")) {
        return Err(Failure::unequal("the codes of the transaction unit", "JG500 to JG599", &codes));
    }
    codes.sort_unstable();
    codes.dedup();
    if codes.len() != own {
        return Err(Failure::unequal("the count of codes, one a refusal", &own, &codes.len()));
    }
    let unit = Refusal::Unit(UnitRefusal::IdNotVersion7);
    let passed = Refusal::Record(RecordRefusal::LineOverflow);
    if unit.code() == UnitRefusal::IdNotVersion7.code() && passed.code() == RecordRefusal::LineOverflow.code() {
        Ok(())
    } else {
        Err(Failure::unequal("the codes two passed-up refusals show", &(UnitRefusal::IdNotVersion7.code(), RecordRefusal::LineOverflow.code()), &(unit.code(), passed.code())))
    }
}

#[test]
fn correct_a_cause_names_every_refusal_of_every_unit_and_round_trips_through_its_code() -> Result<(), Failure> {
    let mut all: Vec<Cause> = own("transaction/src/refusal.rs", "Refusal", Refusal::from_number, Refusal::code)?.iter().map(|r| Cause::Transaction(r.clone())).collect();
    all.extend(own("trigger/src/refusal.rs", "Refusal", TriggerRefusal::from_number, TriggerRefusal::code)?.iter().map(|r| Cause::Trigger(r.clone())));
    all.extend(own("record/src/refusal.rs", "Refusal", RecordRefusal::from_number, RecordRefusal::code)?.iter().map(|r| Cause::Record(r.clone())));
    all.extend(own("base/src/refusal.rs", "Refusal", UnitRefusal::from_number, UnitRefusal::code)?.iter().map(|r| Cause::Unit(r.clone())));
    for cause in all {
        let again = good("its own code", <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number()))?;
        if again != cause {
            return Err(Failure::unequal("the cause read back through its code", &cause, &again).within(cause.code()));
        }
    }
    Ok(())
}

#[test]
fn ssot_the_transactions_table_copies_no_field_of_its_trigger() -> Result<(), Failure> {
    // founder-rulings.md#state: "4. confirm it. ssot is a must", "9. leave and clean": the agent and the action are the
    // trigger's, read through the trigger the transaction names.
    let transactions = <Header<Cause, base::mark::Lent> as Stored>::table().to_string(PostgresQueryBuilder);
    let names: Vec<String> = <Header<Cause, base::mark::Lent> as Stored>::columns().iter().map(sea_query::Iden::to_string).collect();
    for copied in ["agent_id", "action_id"] {
        if transactions.contains(copied) || names.iter().any(|name| name == copied) {
            return Err(Failure::unequal("the transactions table, which copies no field of its trigger", "no such column", &(copied, &transactions)));
        }
    }
    Ok(())
}

#[test]
fn connected_every_unit_a_path_names_must_be_known() -> Result<(), Failure> {
    let w = World::new()?;
    let tx = sale(&w)?;
    let mut named: Vec<Uuid> = Vec::new();
    for path in tx.paths() {
        named.push(path.from());
        named.push(path.to());
    }
    good("every unit known", tx.connected(&named))?;
    let first = named.first().copied().ok_or_else(|| Failure::missing("path of a sale", &tx))?;
    let missing: Vec<Uuid> = named.iter().filter(|unit| **unit != first).copied().collect();
    want("a unit no start names", tx.connected(&missing), &Refusal::PathUnitUnknown)?;
    want("no unit known", tx.connected(&[]), &Refusal::PathUnitUnknown)
}

#[test]
fn correct_a_cause_is_the_unit_that_owns_its_code() -> Result<(), Failure> {
    let passed = [
        (Cause::of_transaction(Refusal::Unit(UnitRefusal::IdNotVersion7)), Cause::Unit(UnitRefusal::IdNotVersion7)),
        (Cause::of_transaction(Refusal::Record(RecordRefusal::LineOverflow)), Cause::Record(RecordRefusal::LineOverflow)),
        (Cause::of_transaction(Refusal::PathUnitUnknown), Cause::Transaction(Refusal::PathUnitUnknown)),
        (Cause::of_record(RecordRefusal::Unit(UnitRefusal::StoredNull)), Cause::Unit(UnitRefusal::StoredNull)),
        (Cause::of_record(RecordRefusal::HoldingBelowZero), Cause::Record(RecordRefusal::HoldingBelowZero)),
    ];
    for (made, wanted) in passed {
        if made != wanted {
            return Err(Failure::unequal("the cause, of the unit that owns its code", &wanted, &made));
        }
    }
    Ok(())
}

#[test]
fn correct_a_cause_of_the_declarations_round_trips_through_its_code_and_is_the_unit_that_owns_it() -> Result<(), Failure> {
    use engine::declaration::refusal::Refusal as DeclarationRefusal;
    for refusal in own("engine/src/declaration/refusal.rs", "Refusal", DeclarationRefusal::from_number, DeclarationRefusal::code)? {
        let cause = Cause::Declaration(refusal.clone());
        let again = good("its own code", <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number()))?;
        if again != cause {
            return Err(Failure::unequal("the cause read back through its code", &cause, &again).within(cause.code()));
        }
        let own_cause = Cause::of_declaration(refusal.clone().into());
        if own_cause != cause {
            return Err(Failure::unequal("the cause of a refusal of the declarations", &cause, &own_cause).within(&refusal));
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
            return Err(Failure::unequal("the cause, of the unit that owns its code", &wanted, &made));
        }
    }
    if Cause::Declaration(DeclarationRefusal::AttributeNotDeclared).code() == "JG056"
        && Cause::Declaration(DeclarationRefusal::DeclarationInUse).code() == "JG057"
    {
        Ok(())
    } else {
        Err(Failure::unequal("the two codes of rule 13", &("JG056", "JG057"), &(Cause::Declaration(DeclarationRefusal::AttributeNotDeclared).code(), Cause::Declaration(DeclarationRefusal::DeclarationInUse).code())))
    }
}

#[test]
fn correct_a_cause_of_a_fact_round_trips_through_its_code_and_a_passed_up_refusal_is_the_unit_that_owns_it() -> Result<(), Failure> {
    use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
    for refusal in own("engine/src/declaration/refusal.rs", "FactRefusal", FactRefusal::from_number, FactRefusal::code)? {
        let cause = Cause::Fact(refusal.clone());
        let again = good("its own code", <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number()))?;
        if again != cause {
            return Err(Failure::unequal("the cause read back through its code", &cause, &again).within(cause.code()));
        }
        let own_cause = Cause::of_declaration(refusal.clone());
        if own_cause != cause {
            return Err(Failure::unequal("the cause of a refusal of a fact", &cause, &own_cause).within(&refusal));
        }
    }
    let passed = [
        (FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch), Cause::Declaration(DeclarationRefusal::ValueTypeMismatch)),
        (FactRefusal::Declaration(DeclarationRefusal::Unit(UnitRefusal::IdNotVersion7)), Cause::Unit(UnitRefusal::IdNotVersion7)),
        (FactRefusal::Declaration(DeclarationRefusal::Unit(base::refusal::Refusal::TextTooLong)), Cause::Unit(base::refusal::Refusal::TextTooLong)),
    ];
    for (refusal, wanted) in passed {
        let made = Cause::of_declaration(refusal.clone());
        if made != wanted {
            return Err(Failure::unequal("the cause of a passed-up refusal of a fact", &wanted, &made).within(&refusal));
        }
    }
    if Cause::Unit(base::refusal::Refusal::FactTypeUnknown).code() == "JG317" && Cause::Fact(FactRefusal::FactNotAllowed).code() == "JG084" {
        Ok(())
    } else {
        Err(Failure::unequal("the codes of the two fact refusals", &("JG317", "JG084"), &(Cause::Unit(base::refusal::Refusal::FactTypeUnknown).code(), Cause::Fact(FactRefusal::FactNotAllowed).code())))
    }
}

#[test]
fn audited_each_way_a_stored_outcome_can_be_wrong_is_refused_by_its_own_code() -> Result<(), Failure> {
    let w = World::new()?;
    let applied = sale(&w)?;
    let refused = good("a refusal", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1)?, Cause::Unit(UnitRefusal::IdMalformed), base::fact::Facts::None))?;
    // The outcome is the refusal's presence: a stored outcome has one way to be wrong, a number no refusal's code has.
    let read_with = |tx: &Transaction<Cause, base::mark::Lent>, code: Option<Cell>| -> Result<Result<Outcome<Cause>, Refusal>, Failure> {
        let mut row = Row::<Strict>::of(tx.header())?;
        if let Some(cell) = code {
            row.replace("refusal_code", cell)?;
        }
        Ok(Header::<Cause, base::mark::Read>::read(&row).map(|header| header.outcome()))
    };
    want("a refused one that names a number no refusal has", read_with(&refused, Some(Cell::Int(999)))?, &Refusal::CauseNumberUnknown)?;
    good("the refusal as stored", read_with(&refused, None)?).map(|_ok| ())?;
    good("the applied as stored", read_with(&applied, None)?).map(|_ok| ())
}

/// A fact checked against a declaration of text of letters and spaces, 1 to 20 long, under `attribute`.
fn text_fact(attribute: &str, text: &str) -> Result<engine::declaration::fact::CheckedFact, Failure> {
    use engine::declaration::fact::{Class, FactDeclaration, StatedLimits};
    use base::fact::FactValue;
    let limits = StatedLimits::text(1, 20, engine::declaration::format::of([Class::Letter, Class::Space])?);
    let declared = FactDeclaration::parse(attribute, &limits)?;
    Ok(declared.check(&FactValue::text(text)?)?)
}

/// The facts of a transaction, each added in the order given.
fn given(facts: Vec<engine::declaration::fact::CheckedFact>) -> base::fact::Facts {
    facts.into_iter().map(base::fact::Fact::from).fold(base::fact::Facts::None, base::fact::Facts::with)
}

/// A fact of number type, 0 to 100, under `attribute`.
fn number_fact(attribute: &str, number: i64) -> Result<engine::declaration::fact::CheckedFact, Failure> {
    use engine::declaration::fact::{FactDeclaration, StatedLimits};
    use base::fact::FactValue;
    let limits = StatedLimits::number(0, 100);
    let declared = FactDeclaration::parse(attribute, &limits)?;
    Ok(declared.check(&FactValue::number(number))?)
}

#[test]
fn correct_a_transaction_holds_its_checked_facts_in_attribute_order_each_attribute_once_a_refusal_too() -> Result<(), Failure> {
    let w = World::new()?;
    let (first, second) = (id::issue().to_string(), id::issue().to_string());
    let facts = vec![number_fact(&second, 7)?, text_fact(&first, "paid in cash")?];
    let tx = good("a sale with two facts", Transaction::<Cause, _>::applied(&transaction::Trigged::by(&w.trigger), new_id(), "sold", at(7)?, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(w.pay(5)?, given(facts.clone()), record::effect::Effect::Changes, &transaction::changes::Asked::none())?))?;
    let held: Vec<String> = tx.facts().iter().map(|fact| fact.attribute().to_string()).collect();
    let mut wanted = vec![first.clone(), second.clone()];
    wanted.sort();
    if held != wanted {
        return Err(Failure::unequal("the attributes of the facts, in order", &wanted, &held));
    }
    if tx.fact_rows().len() != 2 || tx.fact_rows().iter().any(|row| row.transaction() != tx.header().id() || row.wall() != w.wall) {
        return Err(Failure::unequal("the two fact rows, each of its transaction and wall", &(2, tx.header().id(), w.wall), &tx.fact_rows()));
    }
    let twice = vec![text_fact(&first, "paid")?, text_fact(&first, "paid in cash")?];
    want("one attribute twice", Transaction::<Cause, _>::applied(&transaction::Trigged::by(&w.trigger), new_id(), "sold", at(7)?, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(w.pay(5)?, given(twice), record::effect::Effect::Changes, &transaction::changes::Asked::none())?), &Refusal::FactAttributeRepeated)?;
    let cause = Cause::Transaction(Refusal::PathUnitUnknown);
    let refused = good("a refusal with its facts", Transaction::<Cause, _>::refused(&transaction::Trigged::by(&w.trigger), new_id(), "no", at(7)?, record::start::Under::of("Transaction", 1)?, cause.clone(),given(facts)))?;
    if refused.facts().len() == 2 && refused.paths().is_empty() { Ok(()) } else { Err(Failure::unequal("a refusal that keeps its facts and moves no value", "two facts and no path", &refused)) }
}

#[test]
fn deterministic_a_changed_fact_changes_the_leaf_and_the_order_facts_are_given_in_does_not() -> Result<(), Failure> {
    let w = World::new()?;
    let id = new_id();
    let (first, second) = (id::issue().to_string(), id::issue().to_string());
    let leaf = |facts| -> Result<[u8; 32], Failure> { Ok(good("a transaction", Transaction::<Cause, _>::applied(&transaction::Trigged::by(&w.trigger), id, "sold", at(7)?, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(w.pay(5)?, given(facts), record::effect::Effect::Changes, &transaction::changes::Asked::none())?))?.leaf()) };
    let one = leaf(vec![text_fact(&first, "cash")?, number_fact(&second, 7)?])?;
    let swapped = leaf(vec![number_fact(&second, 7)?, text_fact(&first, "cash")?])?;
    if one != swapped {
        return Err(Failure::unequal("the leaf of the same facts given in another order", &one, &swapped));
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
            return Err(Failure::unequal("the leaf of a changed fact", "another leaf", &other).within(what));
        }
    }
    Ok(())
}

/// A transaction read back from its header row, its path rows and its fact rows.
fn assembled_with_facts(trigger: &Proven, header: &Row, paths: &[Row], facts: &[Row]) -> Result<Transaction<Cause, base::mark::Read>, Refusal> {
    use transaction::fact::Row as FactRow;
    match Header::<Cause, base::mark::Read>::read(header) {
        Err(refusal) => Err(refusal),
        Ok(header) => {
            match paths.iter().map(|row| PathRow::<base::mark::Read>::read(row).map(PathRow::into_path)).collect::<Result<Vec<_>, _>>() {
                Err(refusal) => Err(refusal),
                Ok(path_rows) => match facts.iter().map(|row| FactRow::<base::mark::Read>::read(row).map(FactRow::into_fact)).collect::<Result<Vec<_>, _>>() {
                    Err(refusal) => Err(refusal),
                    Ok(fact_rows) => Transaction::<Cause, _>::assemble(header, &transaction::Trigged::by(trigger), path_rows, fact_rows),
                },
            }
        }
    }
}

#[test]
fn audited_stored_facts_are_read_back_as_the_same_transaction_and_a_changed_or_missing_fact_row_is_refused() -> Result<(), Failure> {
    let w = World::new()?;
    let (first, second) = (id::issue().to_string(), id::issue().to_string());
    let facts = vec![text_fact(&first, "cash")?, number_fact(&second, 7)?];
    let tx = good("a sale with facts", Transaction::<Cause, _>::applied(&transaction::Trigged::by(&w.trigger), new_id(), "sold", at(7)?, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(w.pay(5)?, given(facts), record::effect::Effect::Changes, &transaction::changes::Asked::none())?))?;
    let (header_row, path_rows) = stored(&tx)?;
    let fact_rows = || tx.fact_rows().iter().map(Row::of).collect::<Result<Vec<Row>, Failure>>();
    let mut backwards = fact_rows()?;
    backwards.reverse();
    let again = good("its own rows in any order", assembled_with_facts(&w.trigger, &header_row, &path_rows, &backwards))?;
    if again != tx.kept() {
        return Err(Failure::unequal("the transaction with facts assembled from its rows in another order", &tx.kept(), &again));
    }
    let number = Cell::Int(base::fact::FactType::Number.number());
    let mut changed = fact_rows()?;
    changed.iter_mut().find(|row| matches!(row.named("fact_type"), Ok(cell) if *cell == number)).ok_or_else(|| Failure::missing("fact of a number", &tx))?.replace("value", Cell::Bytes(8_i64.to_be_bytes().to_vec()))?;
    want("a fact's value changed", assembled_with_facts(&w.trigger, &header_row, &path_rows, &changed), &Refusal::LeafMismatch)?;
    let mut missing = fact_rows()?;
    let _gone = missing.pop();
    want("a fact row missing", assembled_with_facts(&w.trigger, &header_row, &path_rows, &missing), &Refusal::LeafMismatch)?;
    want("no fact rows", assembled_with_facts(&w.trigger, &header_row, &path_rows, &[]), &Refusal::LeafMismatch)?;
    let mut unknown = fact_rows()?;
    unknown.first_mut().ok_or_else(|| Failure::missing("first fact", &tx))?.replace("fact_type", Cell::Int(99))?;
    want("a type no fact has", assembled_with_facts(&w.trigger, &header_row, &path_rows, &unknown), &Refusal::Unit(base::refusal::Refusal::FactTypeUnknown))?;
    let mut short = fact_rows()?;
    short.iter_mut().find(|row| matches!(row.named("fact_type"), Ok(cell) if *cell == number)).ok_or_else(|| Failure::missing("fact of a number", &tx))?.replace("value", Cell::Bytes(vec![7]))?;
    want("a number of one byte", assembled_with_facts(&w.trigger, &header_row, &path_rows, &short), &Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength))
}

#[test]
fn connected_the_transaction_facts_table_is_keyed_by_attribute_and_references_its_transaction() -> Result<(), Failure> {
    use transaction::fact::Row as FactRow;
    let table = <FactRow<'_> as Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["CREATE TABLE \"transaction_facts\"", "PRIMARY KEY", "\"attribute_id\"", "FOREIGN KEY", "REFERENCES \"transactions\"", "CHECK"] {
        if !table.contains(part) {
            return Err(Failure::missing("part of the transaction facts table", &table).within(part));
        }
    }
    Ok(())
}
