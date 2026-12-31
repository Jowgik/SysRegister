//! A holding changes only by the paths of a transaction (design.md, section 5; design-gates.md, gate 1). One path from a unit
//! to another moves both holdings; each measure's holdings change by amounts that sum to zero, and two measures never net;
//! a unit's sides are checked after all the paths, so it may dip below zero between two paths and be back, and may not end
//! below; value enters only through a unit declared to owe. Each refusal stands beside its good case.

use crate::common::{path, ValueWorld, Lane, World, applied, denied, holdings, ok, one, run, versions};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use base::id::Uuid;
use record::refusal::Refusal as RecordRefusal;
use record::value::HoldingRow;
use engine::cause::Cause;
use engine::writer::Writer;
use std::collections::BTreeMap;
use support::failure::Failure;

const BELOW: Cause = Cause::Record(RecordRefusal::HoldingBelowZero);
const ABOVE: Cause = Cause::Record(RecordRefusal::HoldingAboveZero);

/// A unit's holding rows as (measure, net, balance), in the order of their transactions.
fn of_unit(rows: &[HoldingRow<base::mark::Read>], unit: Uuid) -> Vec<(Uuid, i64, i64)> {
    rows.iter().filter(|row| row.unit() == unit).map(|row| (row.measure(), row.amount(), row.balance())).collect()
}

#[track_caller]
fn same(what: &str, got: &[(Uuid, i64, i64)], want: &[(Uuid, i64, i64)]) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal("the unit's holding rows", want, got).within(what)) }
}

/// How many versions a unit has.
async fn versions_of(lane: &Lane, by: &Writer, unit: Uuid) -> Result<usize, Failure> {
    Ok(versions(lane, by).await?.iter().filter(|row| row.unit() == unit).count())
}

#[test]
fn value_one_path_from_a_to_b_lowers_one_holding_and_raises_the_other() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let (a, b) = (world.began(&writer, World::sides(true, true), "a").await?, world.began(&writer, World::sides(false, true), "b").await?);
        if !holdings(&lane, &writer).await?.is_empty() || versions_of(&lane, &writer, a.unit).await? != 1 || versions_of(&lane, &writer, b.unit).await? != 1 {
            return Err(Failure::unequal("the rows of two starts with no path", "no holding, one version each", &(holdings(&lane, &writer).await?, versions(&lane, &writer).await?)));
        }
        ok(writer.apply(world.command("a transfer", vec![path(world.measure, 5, &a, &b)?])?).await, "a single path from a to b")?;
        let held = holdings(&lane, &writer).await?;
        same("the unit the path leaves", &of_unit(&held, a.unit), &[(world.measure, -5, -5)])?;
        same("the unit the path reaches", &of_unit(&held, b.unit), &[(world.measure, 5, 5)])?;
        if held.len() != 2 || versions_of(&lane, &writer, a.unit).await? != 2 || versions_of(&lane, &writer, b.unit).await? != 2 {
            return Err(Failure::unequal("the rows a path writes", "one holding row and one version for each of the two units", &(held, versions(&lane, &writer).await?)));
        }
        // A second path in the other direction lowers b and raises a: balances follow the holdings before.
        ok(writer.apply(world.command("a part back", vec![path(world.measure, 2, &b, &a)?])?).await, "a path back")?;
        let held = holdings(&lane, &writer).await?;
        same("a after the second path", &of_unit(&held, a.unit), &[(world.measure, -5, -5), (world.measure, 2, -3)])?;
        same("b after the second path", &of_unit(&held, b.unit), &[(world.measure, 5, 5), (world.measure, -2, 3)])
    })
}

#[test]
fn value_a_path_from_a_unit_that_may_not_owe_is_refused_beside_the_one_from_a_unit_that_may() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let may = world.began(&writer, World::sides(true, true), "may owe").await?;
        let may_not = world.began(&writer, World::sides(false, true), "may not owe").await?;
        let into = world.began(&writer, World::sides(false, true), "may hold").await?;
        denied(writer.apply(world.command("from a unit that may not owe", vec![path(world.measure, 5, &may_not, &into)?])?).await, &BELOW, "below zero")?;
        if !holdings(&lane, &writer).await?.is_empty() {
            return Err(Failure::standing("holding of a refused transaction", &holdings(&lane, &writer).await?));
        }
        ok(writer.apply(world.command("from a unit that may owe", vec![path(world.measure, 5, &may, &into)?])?).await, "the same path from a unit that may owe")?;
        same("the unit that may owe", &of_unit(&holdings(&lane, &writer).await?, may.unit), &[(world.measure, -5, -5)])
    })
}

#[test]
fn value_a_unit_opens_with_a_path_from_a_unit_declared_to_owe_in_a_command_of_its_own() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let owing = world.began(&writer, World::sides(true, true), "the unit declared to owe").await?;
        let (opened, child) = world.starting_valued(World::sides(false, true))?;
        let (cannot, refused_unit) = world.starting_valued(World::sides(true, false))?;
        // A start and a path are two operations, so two acts (design.md 4.2): the unit starts, then a path from an owing unit opens its holding.
        ok(writer.apply(world.command("a start", Vec::new())?.starting(opened)).await, "the unit starts")?;
        ok(writer.apply(world.command("its opening value", vec![path(world.measure, 10, &owing, &child)?])?).await, "a path from an owing unit")?;
        let held = holdings(&lane, &writer).await?;
        same("the new unit", &of_unit(&held, child.unit), &[(world.measure, 10, 10)])?;
        same("the owing unit", &of_unit(&held, owing.unit), &[(world.measure, -10, -10)])?;
        let child_given = versions(&lane, &writer).await?.into_iter().find(|row| row.unit() == child.unit && row.version() == 2);
        let holding_tx = held.iter().find(|row| row.unit() == child.unit).map(HoldingRow::tx);
        let version_tx = child_given.map(|row| row.tx());
        if version_tx != holding_tx {
            return Err(Failure::unequal("the transaction of the new unit's second version, that of the holding the path opened", &holding_tx, &version_tx));
        }
        // Beside it: a start that may not hold cannot be given value, and a start that may hold cannot be given it by a unit that may not owe.
        ok(writer.apply(world.command("a start that may not hold", Vec::new())?.starting(cannot)).await, "the unit that may not hold starts")?;
        let to_cannot = world.command("value to a unit that may not hold", vec![path(world.measure, 1, &owing, &refused_unit)?])?;
        denied(writer.apply(to_cannot).await, &ABOVE, "above zero where the unit may not hold")?;
        let (from_holder, holder) = world.starting_valued(World::sides(false, true))?;
        ok(writer.apply(world.command("a start", Vec::new())?.starting(from_holder)).await, "a unit that may not owe starts")?;
        let held_by_child = world.command("value from a unit that may not owe", vec![path(world.measure, 1, &child, &holder)?])?;
        ok(writer.apply(held_by_child).await, "the new unit holds 10 and may pass 1 on")?;
        denied(
            writer.apply(world.command("more than it holds", vec![path(world.measure, 10, &child, &owing)?])?).await,
            &BELOW,
            "the unit that may not owe passes on more than it holds",
        )
    })
}

#[test]
fn value_sides_are_checked_after_all_the_paths_of_a_transaction() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let (owing, keeper) = (world.began(&writer, World::sides(true, true), "owing").await?, world.began(&writer, World::sides(false, true), "keeper").await?);
        let (sink, source) = (world.began(&writer, World::sides(false, true), "sink").await?, world.began(&writer, World::sides(true, true), "source").await?);
        ok(writer.apply(world.command("the keeper is given 5", vec![path(world.measure, 5, &owing, &keeper)?])?).await, "5 to the keeper")?;
        let out = path(world.measure, 8, &keeper, &sink)?;
        let back = path(world.measure, 8, &source, &keeper)?;
        // The keeper is at -3 after the first path and at 5 after the second: only where it ends counts, in either order.
        ok(writer.apply(world.command("out then back", vec![out.clone(), back.clone()])?).await, "below zero between two paths and back")?;
        ok(writer.apply(world.command("back then out", vec![back.clone(), out.clone()])?).await, "the same two paths in the other order")?;
        same("the keeper after both", &of_unit(&holdings(&lane, &writer).await?, keeper.unit), &[(world.measure, 5, 5)])?;
        // Beside them: the first path alone ends the keeper below zero where it may not owe.
        denied(writer.apply(world.command("out only", vec![out])?).await, &BELOW, "ending below zero where the unit may not owe")?;
        same("the keeper after the refusal", &of_unit(&holdings(&lane, &writer).await?, keeper.unit), &[(world.measure, 5, 5)])
    })
}

#[test]
fn value_two_measures_never_net() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let (a, b) = (world.began(&writer, World::sides(true, true), "a").await?, world.began(&writer, World::sides(true, true), "b").await?);
        let (m, n) = (world.measure, world.other()?);
        // a owes 5 in m and is owed 5 in n in the one transaction: its two holdings are two rows, not a net of zero.
        ok(writer.apply(world.command("two measures", vec![path(m, 5, &a, &b)?, path(n, 5, &b, &a)?])?).await, "a path in each measure")?;
        let held = holdings(&lane, &writer).await?;
        let mut got = of_unit(&held, a.unit);
        got.sort();
        let mut want = vec![(m, -5, -5), (n, 5, 5)];
        want.sort();
        same("a, in each measure on its own", &got, &want)?;
        // Beside it: a unit that holds 5 in n may not owe in m, so 5 in n does not pay for 5 in m.
        let holder = world.began(&writer, World::sides(false, true), "c").await?;
        ok(writer.apply(world.command("c is given 5 in n", vec![path(n, 5, &a, &holder)?])?).await, "5 in n to c")?;
        denied(writer.apply(world.command("c pays in m", vec![path(m, 5, &holder, &b)?])?).await, &BELOW, "5 held in n pays no debt in m")
    })
}

#[test]
fn value_each_measure_of_a_transaction_changes_holdings_by_amounts_that_sum_to_zero() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let (a, b, c) = (
            world.began(&writer, World::sides(true, true), "a").await?,
            world.began(&writer, World::sides(true, true), "b").await?,
            world.began(&writer, World::sides(true, true), "c").await?,
        );
        let (m, other) = (world.measure, world.other()?);
        let paths = vec![
            path(m, 7, &a, &b)?,
            path(m, 3, &b, &c)?,
            path(other, 2, &c, &a)?,
            path(m, -1, &c, &a)?,
            path(other, 9, &b, &c)?,
        ];
        let act = writer.apply(world.command("a mixed act", paths)?).await;
        let tx = applied(act, "five paths in two measures")?.transaction();
        let mut sums: BTreeMap<Uuid, i64> = BTreeMap::new();
        for row in holdings(&lane, &writer).await?.iter().filter(|row| row.tx() == tx) {
            let sum = sums.entry(row.measure()).or_insert(0);
            *sum = sum.checked_add(row.amount()).ok_or_else(|| Failure::overflow("the sum of a measure"))?;
        }
        if sums.len() == 2 && sums.values().all(|sum| *sum == 0) {
            Ok(())
        } else {
            Err(Failure::unequal("the sum of the changes of each measure", "0 in each of two measures", &sums))
        }
    })
}

#[test]
fn value_a_path_in_a_measure_the_wall_never_declared_is_refused_beside_one_in_a_declared_measure() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let undeclared = base::id::issue();
        // The kinds of the two units declare the measure, as a kind may; the wall never declared it.
        let (owing, holding) = (World::sides(true, true), World::sides(false, true));
        let (from_kind, to_kind) = (world.kind_measuring("owes and holds the undeclared", owing, &[world.measure, undeclared])?, world.kind_measuring("holds the undeclared", holding, &[world.measure, undeclared])?);
        let covers = world.covers()?;
        ok(writer.apply(world.moves_by(&from_kind, &covers, "moves to the kind of the unit that owes").await?).await, "the wall moves to the kind of the unit that owes")?;
        ok(writer.apply(world.moves_by(&to_kind, &covers, "moves to the kind of the unit that holds").await?).await, "the wall moves to the kind of the unit that holds")?;
        let ((from_start, a), (to_start, b)) = (world.starting_under(from_kind)?, world.starting_under(to_kind)?);
        ok(writer.apply(world.command("start", Vec::new())?.starting(from_start)).await, "a")?;
        ok(writer.apply(world.command("start", Vec::new())?.starting(to_start)).await, "b")?;
        denied(
            writer.apply(world.command("an undeclared measure", vec![path(undeclared, 5, &a, &b)?])?).await,
            &Cause::Declaration(DeclarationRefusal::MeasureNotDeclared),
            "a holding in a measure no declaration stands for",
        )?;
        if !holdings(&lane, &writer).await?.is_empty() {
            return Err(Failure::standing("holding of a refused transaction", &holdings(&lane, &writer).await?));
        }
        ok(writer.apply(world.command("a declared measure", vec![path(world.measure, 5, &a, &b)?])?).await, "the same path in a declared measure")
    })
}

#[test]
fn value_a_start_stating_an_attribute_its_kind_does_not_describe_is_refused_and_writes_no_unit_beside_the_one_that_states_what_it_describes() -> Result<(), Failure> {
    // The strict side of the world's agent kind (JG1205): a declared attribute the kind does not describe is refused in a start.
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let stranger = base::id::issue();
        let declaration = engine::declaration::fact::FactDeclaration::parse(&stranger.to_string(), &engine::declaration::fact::StatedLimits::text(0, 1_048_576, engine::declaration::format::every()))?;
        ok(writer.apply(world.declaring("declares an attribute no kind describes")?.declaring(engine::command::Declare::Fact(declaration))).await, "the stranger declared")?;
        let before = versions(&lane, &writer).await?.len();
        let kept = world.began(&writer, World::sides(true, true), "the good case: a start of what the kind describes").await?.unit;
        let value = base::fact::FactValue::text(base::text::parse("a stranger")?)?;
        let other = world.starting_valued(World::sides(true, true))?.0.stating(engine::command::FactAsk::new(stranger, value, record::fact::Stance::Assert));
        let cause = Cause::Kind(engine::kind_rules::refusal::Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        denied(writer.apply(world.command("a start stating the stranger", Vec::new())?.starting(other.clone())).await, &cause, "a start stating an attribute its kind does not describe")?;
        let after = versions(&lane, &writer).await?;
        let want = before.checked_add(1).ok_or_else(|| Failure::overflow("the count of versions"))?;
        if after.len() != want || after.iter().any(|row| row.unit() == other.unit()) || !after.iter().any(|row| row.unit() == kept) {
            return Err(Failure::unequal("the version rows, the good start's one more and none for the refused unit", &(want, kept), &after).within(&other.unit()));
        }
        Ok(())
    })
}
