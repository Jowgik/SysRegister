//! Door 1, the second half: a row written around the engine is not only left unnamed, the engine's next decision is made from
//! it (design.md section 7, E4: "the engine never uses a row whose tag fails"; section 1, principle 3: "enforced means a bypass
//! has no effect"). Each test forges one row as a superuser, then asks the engine for what the row would allow. The good case
//! stands beside it: without the forged row the same command is refused, for the right reason.

use crate::common::{Mounting as _, World, denied, ok, one, rows, run};
use support::failure::Failure;
use engine::declaration::fact::FactDeclarationRow;
use store::declaration::fact::FactDeclarationColumn;
use base::id::{self, Uuid};
use base::fact::FactValue;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use base::text;
use record::value::HoldingRow;
use store::record::value::HoldingColumn;
use store::stored::{Cell, Stored};
use engine::cause::Cause;
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::command::{Changing, FactAsk};
use sea_query::Iden;

use crate::tamper::{Attacker, Landed};

/// `cells` with the cell of each named column replaced.
fn edited<S: Stored>(mut cells: Vec<Cell>, edits: &[(&str, Cell)]) -> Result<Vec<Cell>, Failure> {
    let names: Vec<String> = S::columns().iter().map(Iden::to_string).collect();
    for (name, cell) in edits {
        let at = names.iter().position(|column| column == name).ok_or_else(|| Failure::missing("the named column", &names).within(name))?;
        *cells.get_mut(at).ok_or_else(|| Failure::missing("the row's cell for the named column", name))? = cell.clone();
    }
    Ok(cells)
}

fn landed(got: &Landed, what: &str) -> Result<(), Failure> {
    if *got == Landed::Accepted { Ok(()) } else { Err(Failure::unequal("the database's answer to the forged row", &Landed::Accepted, got).within(what)) }
}

#[test]
fn enforced_a_balance_forged_around_the_engine_is_not_spent() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(false, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit that may not owe")?;
        ok(writer.apply(world.change(unit.unit(), 5)?).await, "holding 5, by a path")?;
        // The good case: 1,000 from a unit that holds 5 and may not owe is refused, for the balance.
        denied(writer.apply(world.change(unit.unit(), -1_000)?).await, &Cause::Record(RecordRefusal::HoldingBelowZero), "a spend of 1,000 from 5")?;
        // The attack: a line of the unit's own holding, on a line no row has, with a balance of a billion.
        let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        let last = held.iter().find(|row| row.unit() == unit.unit()).ok_or_else(|| Failure::missing("a holding of the unit", &unit.unit()))?;
        let forged = edited::<HoldingRow>(last.cells()?, &[("line", Cell::Int(100)), ("balance", Cell::Int(1_000_000_000))])?;
        let attacker = Attacker::connect(&lane.url).await?;
        let donor = attacker.tag_of::<HoldingRow>(&last.cells()?).await?;
        landed(&attacker.insert::<HoldingRow>(&forged, &donor).await?, "a holding line")?;
        match writer.apply(world.change(unit.unit(), -1_000)?).await {
            Ok(engine::outcome::Outcome::Refused(done)) if done.cause() == Cause::Record(RecordRefusal::HoldingBelowZero) => Ok(()),
            Ok(engine::outcome::Outcome::Repeated(done)) if done.cause() == Cause::Record(RecordRefusal::HoldingBelowZero) => Ok(()),
            other => Err(Failure::unrefused(&RecordRefusal::HoldingBelowZero, &other).within("FAULT: a balance of a billion written around the engine was spent")),
        }
    })
}

#[test]
fn enforced_a_declaration_forged_around_the_engine_is_not_a_declaration() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let forged_attribute: Uuid = id::issue();
        let ask = FactAsk::new(forged_attribute, FactValue::text(text::parse("a name")?)?, Stance::Assert);
        // The good case: a fact under an attribute no transaction declared is refused JG056.
        denied(
            writer.apply(world.command("states a fact", Vec::new())?.changing(Changing::new(unit.unit()).stating(ask.clone()))).await,
            &Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
            "a fact under an undeclared attribute",
        )?;
        // The attack: the wall's own declaration copied under the new attribute and a transaction no row holds.
        let declared: Vec<FactDeclarationRow<base::mark::Read>> = rows(&lane.walls, &writer, FactDeclarationColumn::Table).await?;
        let own = declared.first().ok_or_else(|| Failure::missing("a declaration of the wall", "its stored fact declarations"))?;
        let forged = edited::<FactDeclarationRow>(
            own.cells()?,
            &[("attribute_id", Cell::Id(forged_attribute)), ("tx_id", Cell::Id(id::issue()))],
        )?;
        let attacker = Attacker::connect(&lane.url).await?;
        let donor = attacker.tag_of::<FactDeclarationRow>(&own.cells()?).await?;
        landed(&attacker.insert::<FactDeclarationRow>(&forged, &donor).await?, "a declaration")?;
        match writer.apply(world.command("states a fact", Vec::new())?.changing(Changing::new(unit.unit()).stating(ask))).await {
            Ok(engine::outcome::Outcome::Refused(done)) if done.cause() == Cause::Declaration(DeclarationRefusal::AttributeNotDeclared) => Ok(()),
            Ok(engine::outcome::Outcome::Repeated(done)) if done.cause() == Cause::Declaration(DeclarationRefusal::AttributeNotDeclared) => Ok(()),
            other => Err(Failure::unrefused(&DeclarationRefusal::AttributeNotDeclared, &other).within("FAULT: a fact under an attribute declared by a row no transaction wrote was accepted")),
        }
    })
}
