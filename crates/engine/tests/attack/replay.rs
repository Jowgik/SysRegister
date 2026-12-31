//! Door 5, replay (design.md section 9, "one sequence per wall orders everything. Replay applies stored changes under the
//! recorded versions and must reproduce every row and hash"; core-rules.md, bar 2). The bars' replay test compares seven tables;
//! this one compares every table the schema creates, over a wall of commands of every sort, and then attacks the order: the same commands
//! in order, in reverse, with two commuting commands swapped, and a caller sending commands that already stand again.

use crate::common::{Attack as _, Mounting as _, Lane, NOTING, SIGNING, STATED, World, founded, recorded, rows, run};
use support::failure::Failure;
use action::fact::Row as ActionFactRow;
use action::Row as ActionRow;
use engine::declaration::end::Ending;
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, FactEndRow, StatedLimits};
use engine::declaration::measure::{MeasureEndRow, MeasureRow};
use node::change::Change;
use node::fact::{Ask, Decision};
use node::link::Beginning;
use node::{Current as NodeCurrent, FactRow as NodeFactRow, Header as NodeHeader, VersionRow as NodeVersionRow};
use base::id as attribute;
use record::fact::FactRow;
use base::fact::FactValue;
use base::id;
use base::id as measure;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use transaction::fact::Row as TransactionFactRow;
use transaction::path::Row as PathRow;
use trigger::fact::Row as TriggerFactRow;
use trigger::Row as TriggerRow;
use engine::command::{ActFact, Changing, Command, Declare, End, Starting};
use engine::refusal_units::{RefusalSealRow, RefusalUnitRow};
use fixture::listing::{listing, stated, stepping};
use unit::records::Entity;
use unit::shelf::Shelf;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::sealing::BlockRow;
use engine::writer::{Clock, Writer};
use action::node::Row as ActNodeRow;
use engine::grant::Row as GrantRow;
use engine::recorded::row::CommandRow;
use engine::schema::{Statement, Step};
use engine::wall_path::PathRow as WallPathRow;
use sea_query::{Iden, TableName, TableRef};
use trigger::key::{KeyEndRow, KeyNamed, KeyRow, OriginKey};
use engine::repeat::RepeatRow;
use transaction::Header;


async fn image(lane: &Lane, writer: &Writer) -> Result<Vec<(String, Vec<String>)>, Failure> {
    macro_rules! table {
        ($list:ident, $imaged:ident, $row:ident $([$life:lifetime])? < $($generic:ty),+ >, $name:expr) => {
            let table = $name;
            $imaged.push(Iden::to_string(&table));
            let held: Vec<$row<$($life,)? $($generic),+>> = rows(&lane.walls, writer, table).await?;
            let mut printed: Vec<String> = held.iter().map(|row| format!("{row:?}")).collect();
            printed.sort();
            $list.push((String::from(stringify!($row)), printed));
        };
    }
    let mut list: Vec<(String, Vec<String>)> = Vec::new();
    let mut imaged: Vec<String> = Vec::new();
    table!(list, imaged, Start<base::mark::Read>, store::record::start::StartColumn::Table);
    table!(list, imaged, VersionRow<base::mark::Read>, store::record::state::VersionColumn::Table);
    table!(list, imaged, FactRow<base::mark::Read>, store::record::fact::FactColumn::Table);
    table!(list, imaged, HoldingRow<base::mark::Read>, store::record::value::HoldingColumn::Table);
    table!(list, imaged, TriggerRow['_]<base::mark::Read>, store::trigger::Column::Table);
    table!(list, imaged, TriggerFactRow['_]<base::mark::Read>, store::trigger::fact::Column::Table);
    table!(list, imaged, Header<engine::cause::Cause, base::mark::Read>, store::transaction::Column::Table);
    table!(list, imaged, PathRow['_]<base::mark::Read>, store::transaction::path::Column::Table);
    table!(list, imaged, TransactionFactRow['_]<base::mark::Read>, store::transaction::fact::Column::Table);
    table!(list, imaged, NodeHeader<base::mark::Read>, store::node::Column::Table);
    table!(list, imaged, NodeVersionRow<base::mark::Read>, store::node::VersionColumn::Table);
    table!(list, imaged, NodeFactRow<base::mark::Read>, store::node::FactColumn::Table);
    table!(list, imaged, NodeCurrent<base::mark::Read>, store::node::CurrentColumn::Table);
    table!(list, imaged, Change<base::mark::Read>, store::node::change::Column::Table);
    table!(list, imaged, ActionRow<base::mark::Read>, store::action::Column::Table);
    table!(list, imaged, ActionFactRow['_]<base::mark::Read>, store::action::fact::Column::Table);
    table!(list, imaged, BlockRow<base::mark::Read>, engine::sealing::BlockColumn::Table);
    table!(list, imaged, FactDeclarationRow<base::mark::Read>, store::declaration::fact::FactDeclarationColumn::Table);
    table!(list, imaged, FactEndRow<base::mark::Read>, store::declaration::end::Ends::Fact);
    table!(list, imaged, MeasureRow<base::mark::Read>, store::declaration::measure::MeasureColumn::Table);
    table!(list, imaged, MeasureEndRow<base::mark::Read>, store::declaration::end::Ends::Measure);
    table!(list, imaged, KeyRow<base::mark::Read>, store::trigger::key::KeyColumn::Table);
    table!(list, imaged, KeyEndRow<base::mark::Read>, store::trigger::key::EndColumn::Table);
    table!(list, imaged, GrantRow<base::mark::Read>, store::grant::Column::Table);
    table!(list, imaged, ActNodeRow<engine::cause::Cause, base::mark::Read>, store::action::node::Column::Table);
    table!(list, imaged, WallPathRow<base::mark::Read>, engine::wall_path::PathColumn::Table);
    table!(list, imaged, CommandRow<base::mark::Read>, engine::recorded::row::CommandColumn::Table);
    table!(list, imaged, RepeatRow<base::mark::Read>, engine::repeat::RepeatColumn::Table);
    table!(list, imaged, RefusalUnitRow<base::mark::Read>, engine::refusal_units::RefusalUnitColumn::Table);
    table!(list, imaged, RefusalSealRow<base::mark::Read>, engine::refusal_units::RefusalSealColumn::Table);
    covered(&imaged)?;
    Ok(list)
}

/// The tables the schema creates, by name, from its one list of steps.
fn created() -> Result<Vec<String>, Failure> {
    let mut names = Vec::new();
    for step in Step::record() {
        if let Statement::Create(table) = step.statement() {
            match table.get_table_name() {
                Some(TableRef::Table(TableName(_, name), _)) => names.push(name.to_string()),
                other => return Err(Failure::unequal("the name of the table this step creates", &"a plain name", &other).within(&step.number())),
            }
        }
    }
    names.sort();
    Ok(names)
}

/// The image must hold exactly the tables the schema creates: a table added to the schema and not to the image fails here.
fn covered(imaged: &[String]) -> Result<(), Failure> {
    let mut held = imaged.to_vec();
    held.sort();
    let schema = created()?;
    let missing: Vec<&String> = schema.iter().filter(|name| !held.contains(name)).collect();
    let unknown: Vec<&String> = held.iter().filter(|name| !schema.contains(name)).collect();
    if missing.is_empty() && unknown.is_empty() {
        Ok(())
    } else {
        let failure = Failure::unequal("FAULT: the tables of the replay image, those the schema creates", &schema, &held);
        Err(failure.within(&("left out of the image", missing, "not created by the schema", unknown)))
    }
}

/// The tables of `list` that hold other rows than the same table of `other`.
fn differing<'a>(list: &'a [(String, Vec<String>)], other: &[(String, Vec<String>)]) -> Vec<&'a str> {
    list.iter().zip(other).filter(|(left, right)| left.1 != right.1).map(|(left, _right)| left.0.as_str()).collect()
}

/// The commands of the wall: declarations, two of them ended, three units each started on its own, a node of two with an
/// approval, a transfer, a refusal, a leave, a rejoin, a third member, a node inside the node, a second origin key begun and ended,
/// and a listing in sold whose kind's next version drops sold, the move to which is refused and records the listing (founder,
/// 2026-12-28: "ok"). The commands at 13 and 14, the starts of a and b, commute.
async fn commands(world: &World) -> Result<Vec<Command>, Failure> {
    let spare = FactDeclaration::parse(&attribute::issue().to_string(), &World::any_text())?;
    let spare_fact = world.declaring("declares what will end")?.declaring(Declare::Fact(spare));
    let spare_measure = world.declaring("declares a measure to end")?.declaring(Declare::Measure(measure::parse(&measure::issue().to_string())?));
    let ends = world
        .declaring("ends both")?
        .ending(End::Fact(Ending::parse(&spare_fact.transaction().to_string(), 1)?))
        .ending(End::Measure(Ending::parse(&spare_measure.transaction().to_string(), 1)?));
    let number = attribute::issue();
    let counting = FactDeclaration::parse(&number.to_string(), &StatedLimits::number(1, 10))?;
    let yes_no = world.approval;
    let approving = FactDeclaration::parse(&yes_no.to_string(), &StatedLimits::yes_no(0, 1))?;
    let (a, b, c) = (world.valued_starting(World::sides(false, true))?, world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
    let node_of_ab = world.command("a node of a and b", Vec::new())?;
    let first = Beginning::by(world.wall, node_of_ab.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(&b).stating(Ask::from(approving.approve(Decision::Approved)?));
    let node_of_c = world.command("a node of c", Vec::new())?;
    let inner = Beginning::by(world.wall, node_of_c.transaction(), 0, &c, crate::common::node_under()?)?.stating(crate::common::node_open()?);
    let second = OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => world.agent }, &world.secret)?.public();
    let second_id = second.id();
    let transfer = world.command("a transfer", vec![world.path(5, a.unit(), b.unit())?])?;
    let sells = world.command("a sells", Vec::new())?.changing(Changing::new(a.unit()).stating(world.fact("sold")?));
    let standing = world.covers()?;
    let (shelf, listed) = Shelf::<Entity>::of(world.project).declared("listing", listing(world.attribute, &[("open", "sold"), ("sold", "open")])?)?;
    let (_shelf, narrowed) = shelf.declared("listing", listing(world.attribute, &[("open", "held")])?)?;
    let on_sale = Starting::of_version(&listed)?.stating(stated(world.attribute, "open")?);
    let to_listing = world.moves_by(&listed, &standing, "moves to the listing kind").await?;
    let to_narrowed = world.moves_by(&narrowed, &standing, "moves to the listing version the sold listing breaks").await?;
    let mut list: Vec<Command> = vec![world.bootstrap()?.into(), world.moves_to_node_kind().await?];
    list.extend(world.moves_to_valued_kinds().await?);
    list.extend(vec![
        world.opens_treasury()?,
        spare_fact.into(),
        spare_measure.into(),
        ends.into(),
        world.declaring("declares a number and a yes or no")?.declaring(Declare::Fact(counting)).into(),
        world.moves_to("moves to the transaction kind that states a number", STATED, World::stated_kind(&[number])?, &[number]).await?,
        world.moves_to("moves to the operation kind that states a number", NOTING, world.noting_kind(&[number])?, &[number]).await?,
        world.declares_signing(&[number]).await?,
        world.command("unit a", Vec::new())?.starting(a.clone()).trigger_stating(ActFact::new(number, FactValue::number(3))).trigger_under(SIGNING, 1)?,
        world.command("unit b", Vec::new())?.starting(b.clone()),
        world.command("unit c", Vec::new())?.starting(c.clone()).transaction_stating(ActFact::new(number, FactValue::number(5))).transaction_under(STATED, 1)?,
        // b's act states its action fact by a call of the operation kind that describes it, handing b in.
        world.notes("unit b is noted", b.unit(), "noted")?.action_stating(ActFact::new(number, FactValue::number(4))),
        world.change(a.unit(), 100)?,
        world.change(c.unit(), 7)?,
        node_of_ab.beginning(first.clone()),
        transfer,
        sells,
        world.change(a.unit(), -1_000)?,
        // The same overdraw again by the same agent: a repeat, so the image holds a repeat row (Decided 2026-11-14b, A and B).
        world.change(a.unit(), -1_000)?,
        world.command("b leaves", Vec::new())?.leaving(&b, &first),
        world.command("b joins again", Vec::new())?.joining(&b, &first),
        world.command("c joins", Vec::new())?.joining(&c, &first),
        node_of_c.beginning(inner.clone()),
        world.command("the inner node joins the node", Vec::new())?.joining(&inner, &first),
        world.command("begins a second key", Vec::new())?.beginning_key(second),
        world.command("ends the second key", Vec::new())?.ending_key(second_id),
        to_listing,
        world.starts(&on_sale)?,
        stepping(world, on_sale.unit(), "sold")?,
        // Refused: the listing in sold breaks the version, so the image holds a refusal unit row and its seal.
        to_narrowed,
    ]);
    Ok(list)
}

async fn apply_all(writer: &Writer, list: &[Command]) -> Result<Vec<Outcome>, Failure> {
    let mut outcomes = Vec::new();
    for command in list {
        outcomes.push(writer.apply(command.clone()).await?);
    }
    Ok(outcomes)
}

/// The first database: the commands applied on the system clock; its image and outcomes, and the header a replay reopens from.
async fn first_run(world: &mut World) -> Result<(Vec<Command>, Vec<Outcome>, Vec<(String, Vec<String>)>, Header<engine::cause::Cause, base::mark::Read>, Lane), Failure> {
    let (first, writer) = founded(world, Clock::System).await?;
    let list = Box::pin(commands(world)).await?;
    let outcomes = apply_all(&writer, &list).await?;
    let header = recorded(&first.walls, &writer).await?;
    let held = image(&first, &writer).await?;
    Ok((list, outcomes, held, header, first))
}

/// The times a replay runs on: the founding act's outcome and then every command's.
fn times(world: &World, outcomes: &[Outcome]) -> Result<Vec<Outcome>, Failure> {
    let mut all = vec![world.founded()?];
    all.extend(outcomes.iter().cloned());
    Ok(all)
}

/// The commands `list` on a second database, in the times of `outcomes`.
async fn second_run(first: &Lane, world: &World, header: &Header<engine::cause::Cause, base::mark::Read>, outcomes: &[Outcome], list: &[Command]) -> Result<(Vec<Outcome>, Vec<(String, Vec<String>)>), Failure> {
    let second = first.sharing().await?;
    let writer = second.refound(world, header, Clock::Replay(times(world, outcomes)?)).await?;
    let again = apply_all(&writer, list).await?;
    Ok((again, image(&second, &writer).await?))
}

#[test]
fn deterministic_the_same_commands_in_the_same_order_reproduce_every_row_of_every_table() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes().approving();
        let (list, outcomes, first, header, lane) = first_run(&mut world).await?;
        let (again, second) = second_run(&lane, &world, &header, &outcomes, &list).await?;
        if outcomes != again {
            return Err(Failure::unequal("the answers of a second database to the same commands", &outcomes, &again));
        }
        let tables: Vec<&str> = differing(&first, &second);
        if !tables.is_empty() {
            return Err(Failure::standing("FAULT: the tables a replay in the same order holds other rows in", &tables));
        }
        // The wall is not trivial: every table of the image holds a row, so none is left out of the comparison.
        let empty: Vec<&str> = first.iter().filter(|(_name, printed)| printed.is_empty()).map(|(name, _printed)| name.as_str()).collect();
        if !empty.is_empty() {
            return Err(Failure::standing("the tables the wall holds no row in, which the comparison does not see", &empty));
        }
        // The structure the comparison holds: an action realized under the operation kind its call names, a transaction under the transaction kind its act names.
        for (table, kind) in [("ActionRow", NOTING), ("Header", STATED)] {
            if !first.iter().any(|(name, printed)| name == table && printed.iter().any(|row| row.contains(kind))) {
                return Err(Failure::missing("FAULT: a row of this table realized under this kind, the act's own, in the image", &(table, kind)));
            }
        }
        Ok(())
    })
}

#[test]
fn deterministic_the_same_commands_in_reverse_order_and_with_two_commuting_commands_swapped_give_other_blocks() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes().approving();
        let (list, outcomes, first, header, lane) = first_run(&mut world).await?;
        let (_first_answers, before) = second_run(&lane, &world, &header, &outcomes, &list).await?;
        let in_order = differing(&first, &before);
        if !in_order.is_empty() {
            return Err(Failure::standing("the tables that differ in the good case, a replay in order", &in_order));
        }
        // Reverse: the wall's first command stays first (nothing else can precede the declarations); the rest reversed.
        let mut reversed = list.clone();
        reversed.get_mut(1..).ok_or_else(|| Failure::missing("a command after the first, among this many", &list.len()))?.reverse();
        let (_answers, backwards) = second_run(&lane, &world, &header, &outcomes, &reversed).await?;
        let reversed_tables = differing(&first, &backwards);
        if !reversed_tables.contains(&"BlockRow") || !reversed_tables.contains(&"Header") {
            return Err(Failure::missing("FAULT: the blocks and the transactions, among the tables the reverse order changes", &reversed_tables));
        }
        // Two units started on their own commute: their rows are the same but for the order and the times they were made in.
        let mut swapped = list.clone();
        swapped.swap(13, 14);
        let (_answers, crossed) = second_run(&lane, &world, &header, &outcomes, &swapped).await?;
        let crossed_tables = differing(&first, &crossed);
        if crossed_tables.contains(&"BlockRow") { Ok(()) } else { Err(Failure::missing("FAULT: the blocks, among the tables two swapped commands change", &crossed_tables)) }
    })
}

#[test]
fn deterministic_a_command_sent_again_after_it_stands_is_not_applied_a_second_time() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes().approving();
        let (first, writer) = founded(&mut world, Clock::System).await?;
        let list = Box::pin(commands(&world)).await?;
        let outcomes = apply_all(&writer, &list).await?;
        let applied = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
        // All but the overdraw and its repeat (Decided 2026-11-14b, A and B) and the refused move to the listing version.
        let want = list.len().checked_sub(3).ok_or_else(|| Failure::overflow("fewer than three commands"))?;
        if applied != want {
            return Err(Failure::unequal("the commands the first run applied, all but the overdraw, its repeat and the refused move", &want, &applied));
        }
        let before = image(&first, &writer).await?;
        for (place, command) in list.iter().enumerate() {
            // A retry by the same key is answered with the outcome it had (design.md section 11, "callers retry by key"); an
            // outcome that is a new transaction is a second application.
            match writer.apply(command.clone()).await {
                Ok(outcome) if outcomes.get(place) == Some(&outcome) => {}
                Ok(Outcome::Applied(done)) => return Err(Failure::unequal("FAULT: the command at this place, sent again", &"not applied a second time", &done).within(&place)),
                Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(Refusal::UniqueViolation(_)) => {}
                Err(other) => return Err(Failure::unequal("the command at this place, sent again", &"a refusal or a unique violation", &other).within(&place)),
            }
        }
        // Not a row of the units, versions, holdings, facts or paths is added by any of them.
        let after = image(&first, &writer).await?;
        let grown: Vec<&str> = differing(&before, &after).into_iter().filter(|name| ["Start", "VersionRow", "FactRow", "HoldingRow", "PathRow"].contains(name)).collect();
        if grown.is_empty() { Ok(()) } else { Err(Failure::standing("FAULT: the tables a command sent again changed", &grown)) }
    })
}
