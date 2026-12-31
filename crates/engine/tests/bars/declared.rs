//! What a wall declares (founder-rulings.md#fact-and-unit: "no kinds in the core units"), by the bars it touches: correct (a
//! fact of a declared attribute is taken, beside the refusals JG056, JG057 and the others, each with its exact code),
//! immutable (a declaration is never changed, an end is a new row), SSOT (what stands is read from the declaration rows and the
//! end rows), connected (a row that names no declaration is refused by its own reference), enforced (another wall reads none of
//! a wall's declarations), atomic (a refused declaration leaves nothing of its command), deterministic (replay gives the same
//! rows, the reverse order different ones), concurrent (declaring and ending at once, 20 rounds) and audited (a declaration and
//! a refusal show who, under which action, and why). No test names a declaration in advance: an attribute and a measure are
//! issued ids a declaration states, no unit (nothing is started to name one), and no kind is declared: the core has none, and
//! a test that wants one builds it from these declarations.

use base::text;
use base::id as measure;
use base::id as attribute;
use crate::common::{Bars as _, Failure, Image, Lane, World, applied, count, denied, founded, image, lane, ok, one, recorded, refused, rows, run};
use engine::declaration::end::{Declared, Ended, Ending};
use store::declaration::end::Ends;
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, FactEndRow, StatedLimits};
use store::declaration::fact::FactDeclarationColumn;
use engine::declaration::measure::{MeasureEndRow, MeasureRow};
use store::declaration::measure::MeasureColumn;
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::command::{Changing, Command, Declare, DeclaringCommand, End, FactAsk, Starting};
use engine::outcome::{Applied, Outcome};
use engine::schema::Step;
use engine::writer::{Clock, Writer};
use base::fact::FactValue;
use record::fact::Stance;
use store::record::fact::FactColumn;
use record::line;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use store::record::start::StartColumn;
use record::value::Sides;
use std::sync::Arc;
use tokio::sync::Barrier;
use engine::cause::Cause;
use transaction::refusal::Refusal as TransactionRefusal;
use store::transaction::Column;
use base::id::{self, Uuid};
use store::stored::Stored;
use transaction::Header;
pub(crate) use fixture::shared::{letter, TEXT};


const FLAG: i64 = 3;

fn cause(refusal: DeclarationRefusal) -> Cause {
    Cause::Declaration(refusal)
}

/// The attribute a declaration states under `name`, as a fact names it.
fn named(name: Uuid) -> Result<Uuid, Failure> {
    Ok(attribute::parse(&name.to_string())?)
}

fn text_fact(attribute: Uuid, text: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(named(attribute)?, FactValue::text(text::parse(text)?)?, Stance::Assert))
}

fn flag_fact(attribute: Uuid, flag: bool) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(named(attribute)?, FactValue::yes_no(flag), Stance::Assert))
}

fn retraction(attribute: Uuid, text: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(named(attribute)?, FactValue::text(text::parse(text)?)?, Stance::Retract))
}

/// One wall with its writer, and the commands that declare and use attributes and measures on it.
struct Kit {
    world: World,
    lane: Lane,
    writer: Writer,
}

fn world() -> World {
    World::mounting().stating_state_by_its_attribute()
}

async fn kit() -> Result<Kit, Failure> {
    let mut world = world();
    let (lane, writer) = one(&mut world).await?;
    Ok(Kit { world, lane, writer })
}

/// The declaration of `attribute` as a fact of `fact_type` with the widest limits the type takes: any text of letters, digits,
/// spaces and punctuation up to 1 MiB, or a yes or a no.
fn takes_declaration(attribute: Uuid, fact_type: i64) -> Result<FactDeclaration, Failure> {
    let stated = if fact_type == TEXT { World::any_text() } else { StatedLimits::spanned(&base::fact::FactType::from_number(fact_type)?, 0, 1)? };
    Ok(FactDeclaration::parse(&attribute.to_string(), &stated)?)
}

fn holds_declaration(measure: Uuid) -> Result<Uuid, Failure> {
    Ok(measure::parse(&measure.to_string())?)
}

fn ending_of(done: &Applied, line: i64) -> Result<Ending, Failure> {
    Ok(Ending::parse(&done.transaction().to_string(), line)?)
}

fn measure_ending_of(done: &Applied, line: i64) -> Result<Ending, Failure> {
    Ok(Ending::parse(&done.transaction().to_string(), line)?)
}

impl Kit {
    fn declaring(&self, what: &str, declaration: Declare) -> Result<DeclaringCommand, Failure> {
        Ok(self.world.declaring(what)?.declaring(declaration))
    }

    async fn declare(&self, what: &str, declaration: Declare) -> Result<Applied, Failure> {
        self.world.declares_and_names(&self.lane.walls, &self.writer, what, declaration).await
    }

    /// A new attribute name. An attribute is no unit: it is named by the declaration that states it, so nothing is started.
    fn attribute() -> Uuid {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let taken = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b00 | u128::from(taken & 255))
    }

    /// The wall declares the attribute with this value type; the declaration is named by the end that would end it.
    async fn takes(&self, attribute: Uuid, value_type: i64) -> Result<Ending, Failure> {
        let done = self.declare("declares what a fact may state", Declare::Fact(takes_declaration(attribute, value_type)?)).await?;
        ending_of(&done, 1)
    }

    /// The wall declares a new measure; the declaration is named by the end that would end it.
    async fn measures(&self) -> Result<(Uuid, Ending), Failure> {
        let measure = measure::issue();
        let done = self.declare("declares what a unit may hold", Declare::Measure(holds_declaration(measure)?)).await?;
        Ok((measure, measure_ending_of(&done, 1)?))
    }

    /// The start of a unit stating `fact`; the engine issues its unit's id.
    fn starting_of(&self, fact: FactAsk) -> Result<Starting, Failure> {
        Ok(self.world.valued_start(World::sides(true, true))?.stating(self.world.active()?).stating(fact))
    }

    /// A command that sends `starting`, a start kept so it can be asked again.
    fn sends(&self, starting: &Starting) -> Result<Command, Failure> {
        Ok(self.world.command("starts a unit", Vec::new())?.starting(starting.clone()))
    }

    /// A command that starts a unit stating `fact`, and the id the engine issued to the unit.
    fn start_of(&self, fact: FactAsk) -> Result<(Command, Uuid), Failure> {
        let starting = self.starting_of(fact)?;
        let unit = starting.unit();
        Ok((self.sends(&starting)?, unit))
    }

    fn states(&self, unit: Uuid, fact: FactAsk) -> Result<Command, Failure> {
        Ok(self.world.command("states a fact", Vec::new())?.changing(Changing::new(unit).stating(fact)))
    }

    fn ends(&self, ending: Ending) -> Result<DeclaringCommand, Failure> {
        Ok(self.world.declaring("ends a declaration")?.ending(End::Fact(ending)))
    }

    /// The start of a unit with `sides` stating `fact`, applied on its own command; the id the engine issued to the unit.
    async fn began_in(&self, sides: Sides, fact: FactAsk) -> Result<Uuid, Failure> {
        let starting = self.world.valued_start(sides)?.stating(self.world.active()?).stating(fact);
        let unit = starting.unit();
        ok(self.writer.apply(self.world.starts(&starting)?).await, "a unit started")?;
        Ok(unit)
    }

    /// The command that gives `unit` a holding in `measure`: it owes 1 to the treasury, a path of its own (a holding changes only by a
    /// path, design.md, section 5, and a command holds one primitive, 4.2).
    fn owes_in(&self, unit: Uuid, measure: Uuid) -> Result<Command, Failure> {
        let path = record::path::Move::declared(measure, World::amount(1)?, unit, self.world.treasury()?)?;
        self.world.command("a unit holds value", vec![path])
    }

    /// A unit started with `sides`, stating `fact`, and then owing 1 in `measure`: the outcome of the path, which is what names a
    /// measure no declaration stands for, and the id the engine issued to the unit.
    async fn start_in(&self, sides: Sides, measure: Uuid, fact: FactAsk) -> Result<(Result<Outcome, engine::refusal::Refusal>, Uuid), Failure> {
        let unit = self.began_in(sides, fact).await?;
        Ok((self.writer.apply(self.owes_in(unit, measure)?).await, unit))
    }

    fn ends_measure(&self, ending: Ending) -> Result<DeclaringCommand, Failure> {
        Ok(self.world.declaring("ends a measure")?.ending(End::Measure(ending)))
    }
}

/// The core declares no kind of its own (founder-rulings.md#fact-and-unit: "no kinds in the core units."), and every unit has one
/// (design.md section 4: "every unit has a kind"; founder, 2026-11-17: "every unit must have a kind"): no step of the schema builds
/// a table of kinds, and a kind appears in the schema only as the two columns `kind` and `kind_version` of a unit's own row, which
/// the units step must carry. The declarations a wall makes are an attribute and a measure only. This replaces the checks of the
/// kind's own rule 13 (a kind's attributes, its parent's), which the ruling removed. Changed 2026-11-20 under founder-rulings.md,
/// 2026-11-13: the check that no step's statement names a kind at all contradicted "every unit has a kind" (the units step names the
/// kind and version a unit holds); the old expectation was that no statement contains "kind", the new one is that none does once
/// the two columns of a unit's row are taken out, and that the units step has both.
#[test]
fn correct_the_core_declares_and_keeps_no_kind() -> Result<(), Failure> {
    for step in Step::each() {
        let sql = step.statement().sql().to_lowercase();
        let beside_the_unit_columns = sql.replace("\"kind_version\"", "").replace("\"kind\"", "");
        if step.description().contains("kind") || beside_the_unit_columns.contains("kind") {
            return Err(Failure::unequal("what a step builds", "nothing of a kind", &sql).within(&(step.number(), step.description())));
        }
    }
    let units = Step::Units.statement().sql().to_lowercase();
    if !units.contains("\"kind\"") || !units.contains("\"kind_version\"") {
        return Err(Failure::missing("kind and version of a unit row, as every unit has a kind", &units));
    }
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let _name_ending = kit.takes(name, TEXT).await?;
        let (start, unit) = kit.start_of(text_fact(name, "a unit")?)?;
        ok(kit.writer.apply(start).await, "a start of a unit of a kind is applied")?;
        let units: Vec<Start<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, StartColumn::Table).await?;
        if units.iter().any(|row| row.unit() == unit) { Ok(()) } else { Err(Failure::unequal("the starts kept, the unit's among them", &unit, &units)) }
    })
}

#[test]
fn correct_a_fact_of_a_declared_attribute_is_taken_and_one_no_declaration_stands_for_is_refused_with_jg056() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, weight) = (Kit::attribute(), Kit::attribute());
        let _name_ending = kit.takes(name, TEXT).await?;
        let (start, unit) = kit.start_of(text_fact(name, "a party")?)?;
        ok(kit.writer.apply(start).await, "a unit starts with a name, which the wall declares")?;
        ok(kit.writer.apply(kit.states(unit, text_fact(name, "renamed")?)?).await, "and states it again")?;
        let refusal = refused(
            kit.writer.apply(kit.states(unit, text_fact(weight, "70")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "a unit is refused a weight, which no declaration stands for",
        )?;
        if refusal.cause().code() != "JG056" {
            return Err(Failure::unequal("the refusal's code", "JG056", refusal.cause().code()));
        }
        denied(
            kit.writer.apply(kit.start_of(text_fact(weight, "70")?)?.0).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "a start is refused a fact no declaration stands for",
        )?;
        let _weight_ending = kit.takes(weight, TEXT).await?;
        ok(kit.writer.apply(kit.start_of(text_fact(weight, "12")?)?.0).await, "once declared, the weight is taken")
    })
}

#[test]
fn correct_a_value_of_another_type_than_the_declared_one_is_refused_with_jg060() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, active) = (Kit::attribute(), Kit::attribute());
        let _name_ending = kit.takes(name, TEXT).await?;
        let _active_ending = kit.takes(active, FLAG).await?;
        let (start, unit) = kit.start_of(text_fact(name, "a name")?)?;
        ok(kit.writer.apply(start).await, "text where text is declared")?;
        ok(kit.writer.apply(kit.states(unit, flag_fact(active, true)?)?).await, "a flag where a flag is declared")?;
        let refusal = refused(
            kit.writer.apply(kit.states(unit, flag_fact(name, true)?)?).await,
            &cause(DeclarationRefusal::ValueTypeMismatch),
            "a flag where text is declared",
        )?;
        if refusal.cause().code() == "JG060" { Ok(()) } else { Err(Failure::unequal("the refusal's code", "JG060", refusal.cause().code())) }
    })
}

#[test]
fn correct_an_end_is_refused_with_jg057_while_a_unit_holds_a_current_fact_and_applied_once_it_is_taken_back() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, nick) = (Kit::attribute(), Kit::attribute());
        let _name_ending = kit.takes(name, TEXT).await?;
        let nick_ending = kit.takes(nick, TEXT).await?;
        let (start, unit) = kit.start_of(text_fact(name, "a name")?)?;
        ok(kit.writer.apply(start).await, "a unit")?;
        ok(kit.writer.apply(kit.ends(nick_ending)?).await, "a declaration no unit holds a fact of is ended")?;
        denied(
            kit.writer.apply(kit.states(unit, text_fact(nick, "n")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "after its end the attribute is refused",
        )?;
        let again = kit.takes(nick, TEXT).await?;
        ok(kit.writer.apply(kit.states(unit, text_fact(nick, "n")?)?).await, "declared again by a new row, it is taken")?;
        let refusal = refused(
            kit.writer.apply(kit.ends(again.clone())?).await,
            &cause(DeclarationRefusal::DeclarationInUse),
            "a declaration a unit holds a current fact of cannot be ended",
        )?;
        if refusal.cause().code() != "JG057" {
            return Err(Failure::unequal("the refusal's code", "JG057", refusal.cause().code()));
        }
        ok(kit.writer.apply(kit.states(unit, retraction(nick, "n")?)?).await, "the fact is taken back")?;
        ok(kit.writer.apply(kit.ends(again.clone())?).await, "and the declaration is ended")
    })
}

#[test]
fn correct_a_retraction_of_an_attribute_no_declaration_stands_for_is_refused_with_jg056_and_writes_no_row() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, stray) = (Kit::attribute(), Kit::attribute());
        let _name_ending = kit.takes(name, TEXT).await?;
        let (start, unit) = kit.start_of(text_fact(name, "a name")?)?;
        ok(kit.writer.apply(start).await, "a unit")?;
        ok(kit.writer.apply(kit.states(unit, retraction(name, "a name")?)?).await, "a retraction of a declared attribute is taken")?;
        let before = count(&kit.lane.walls, &kit.writer, FactColumn::Table).await?;
        let refusal = refused(
            kit.writer.apply(kit.states(unit, retraction(stray, "x")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "a retraction of an attribute no declaration stands for",
        )?;
        if refusal.cause().code() != "JG056" {
            return Err(Failure::unequal("the refusal's code", "JG056", refusal.cause().code()));
        }
        let after = count(&kit.lane.walls, &kit.writer, FactColumn::Table).await?;
        if after != before {
            return Err(Failure::unequal("the fact rows after a refused retraction", &before, &after));
        }
        denied(
            kit.writer
                .apply(
                    kit.world
                        .command("starts a unit and takes back what no declaration stands for", Vec::new())?
                        .starting(
                            kit.world.valued_start(World::sides(true, true))?.stating(kit.world.active()?)
                                .stating(text_fact(name, "a name")?)
                                .stating(retraction(stray, "x")?),
                        ),
                )
                .await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "a start that takes back an attribute no declaration stands for",
        )?;
        let ended = kit.takes(stray, TEXT).await?;
        // Rule 1: a retraction of a fact never stated changes nothing (JG512), so the attribute is stated first and the
        // retraction then takes something back.
        denied(
            kit.writer.apply(kit.states(unit, retraction(stray, "x")?)?).await,
            &Cause::Transaction(TransactionRefusal::ChangesNothing),
            "a retraction of a declared attribute the unit never stated changes nothing",
        )?;
        ok(kit.writer.apply(kit.states(unit, text_fact(stray, "x")?)?).await, "once declared, the attribute is stated")?;
        ok(kit.writer.apply(kit.states(unit, retraction(stray, "x")?)?).await, "once declared, the same retraction is taken")?;
        ok(kit.writer.apply(kit.ends(ended)?).await, "the declaration is ended: no unit holds a current fact of it")?;
        denied(
            kit.writer.apply(kit.states(unit, retraction(stray, "x")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "after its end a retraction of it is refused again",
        )
    })
}

#[test]
fn concurrent_a_start_racing_the_declaration_of_the_attribute_it_states_in_twenty_rounds_leaves_a_unit_row_beside_every_applied_start() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let mut orders = (0_u32, 0_u32);
        for round in 0_i32..20_i32 {
            let field = Kit::attribute();
            // A kind names only an attribute a declaration stands for, so the attribute is declared, named by the units' kinds and
            // ended first: the kinds name it while no declaration stands for it, which the race is about.
            let field_ending = kit.takes(field, TEXT).await?;
            ok(kit.writer.apply(kit.ends(field_ending)?).await, "the declaration is ended before the race")?;
            let (start, unit) = kit.start_of(text_fact(field, "x")?)?;
            let declaring = kit.declaring("declares the attribute", Declare::Fact(takes_declaration(field, TEXT)?))?;
            let outcomes = together(&kit.writer, vec![start, declaring.into()]).await?;
            let (Some(started), Some(declared)) = (outcomes.first(), outcomes.get(1)) else {
                return Err(Failure::unequal("the outcomes of two commands sent at once", &2, &outcomes));
            };
            if !took(declared) {
                return Err(Failure::unequal("the declaration of two commands sent at once", "applied", &outcomes).within(&("round", round)));
            }
            let units: Vec<Start<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, StartColumn::Table).await?;
            let has_row = units.iter().any(|row| row.unit() == unit);
            if caused(started, &cause(DeclarationRefusal::AttributeNotDeclared)) && !has_row {
                orders.0 = orders.0.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else if took(started) && has_row {
                orders.1 = orders.1.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else {
                return Err(Failure::unequal("the start, its unit row held only when it is applied", &has_row, &outcomes).within(&("round", round)));
            }
        }
        if orders.0.checked_add(orders.1) == Some(20) { Ok(()) } else { Err(Failure::unequal("the rounds in each order, 20 in all", &20_i32, &orders)) }
    })
}

#[test]
fn concurrent_a_start_racing_the_end_of_a_declaration_it_uses_in_twenty_rounds_one_wins_never_both() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let mut orders = (0_u32, 0_u32);
        for round in 0_i32..20_i32 {
            let field = Kit::attribute();
            let field_ending = kit.takes(field, TEXT).await?;
            let (start, _unit) = kit.start_of(text_fact(field, "x")?)?;
            let outcomes = together(&kit.writer, vec![start, kit.ends(field_ending)?.into()]).await?;
            let (Some(started), Some(end)) = (outcomes.first(), outcomes.get(1)) else {
                return Err(Failure::unequal("the outcomes of two commands sent at once", &2, &outcomes));
            };
            if took(started) && caused(end, &cause(DeclarationRefusal::DeclarationInUse)) {
                orders.0 = orders.0.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else if caused(started, &cause(DeclarationRefusal::AttributeNotDeclared)) && took(end) {
                orders.1 = orders.1.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else {
                return Err(Failure::unequal("the start and the end", "one applied and one refused", &outcomes).within(&("round", round)));
            }
        }
        if orders.0.checked_add(orders.1) == Some(20) { Ok(()) } else { Err(Failure::unequal("the rounds in each order, 20 in all", &20_i32, &orders)) }
    })
}

#[test]
fn correct_a_start_and_a_change_are_refused_a_measure_no_declaration_stands_for_with_jg068() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let open = World::sides(true, true);
        let name = Kit::attribute();
        let _name_ending = kit.takes(name, TEXT).await?;
        let (other, _other_ending) = kit.measures().await?;
        let world_measure = kit.world.measure;
        ok(kit.start_in(open.clone(),world_measure, text_fact(name, "a")?).await?.0, "the world's declared measure")?;
        ok(
            kit.start_in(World::sides(true, false), other, text_fact(name, "b")?).await?.0,
            "another declared measure, with the sides of its own unit",
        )?;
        let refusal = refused(
            kit.start_in(open.clone(),measure::issue(), text_fact(name, "c")?).await?.0,
            &cause(DeclarationRefusal::MeasureNotDeclared),
            "a measure no declaration stands for",
        )?;
        if refusal.cause().code() != "JG068" {
            return Err(Failure::unequal("the refusal's code", "JG068", refusal.cause().code()));
        }
        let unit = kit.began_in(open.clone(),text_fact(name, "f")?).await?;
        let moves = |measure: Uuid| -> Result<Command, Failure> {
            let path = record::path::Move::declared(measure, World::amount(1)?, kit.world.treasury()?, unit)?;
            kit.world.command("moves value", vec![path])
        };
        ok(kit.writer.apply(moves(world_measure)?).await, "a line in a declared measure")?;
        denied(
            kit.writer.apply(moves(measure::issue())?).await,
            &cause(DeclarationRefusal::MeasureNotDeclared),
            "a line of a unit in a measure no declaration stands for",
        )
    })
}

#[test]
fn correct_a_measure_declaration_is_made_once_while_it_stands_and_ended_by_a_new_row_refused_with_jg070_while_a_unit_holds_value_in_it() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let open = World::sides(true, true);
        let name = Kit::attribute();
        let _name_ending = kit.takes(name, TEXT).await?;
        let (held, held_ending) = kit.measures().await?;
        denied(
            kit.writer.apply(kit.declaring("again", Declare::Measure(holds_declaration(held)?))?).await,
            &cause(DeclarationRefusal::MeasureAlreadyDeclared),
            "the same measure twice while it stands",
        )?;
        ok(kit.start_in(open.clone(),held, text_fact(name, "x")?).await?.0, "a unit holds value in the measure")?;
        let refusal = refused(
            kit.writer.apply(kit.ends_measure(held_ending)?).await,
            &cause(DeclarationRefusal::MeasureDeclarationInUse),
            "the measure is held by a unit",
        )?;
        if refusal.cause().code() != "JG070" {
            return Err(Failure::unequal("the refusal's code", "JG070", refusal.cause().code()));
        }
        let spare = measure::issue();
        let spare_declaration = kit.declare("a measure no unit holds", Declare::Measure(holds_declaration(spare)?)).await?;
        let ending = measure_ending_of(&spare_declaration, 1)?;
        ok(kit.writer.apply(kit.ends_measure(ending.clone())?).await, "a measure no unit holds value in is ended")?;
        denied(kit.writer.apply(kit.ends_measure(ending.clone())?).await, &cause(DeclarationRefusal::DeclarationEnded), "an end of a measure ended already")?;
        let missing = Ending::parse(&id::issue().to_string(), 1)?;
        denied(
            kit.writer.apply(kit.ends_measure(missing)?).await,
            &cause(DeclarationRefusal::DeclarationUnknown),
            "an end of a measure declaration no row holds",
        )?;
        denied(
            kit.start_in(open.clone(),spare, text_fact(name, "y")?).await?.0,
            &cause(DeclarationRefusal::MeasureNotDeclared),
            "after its end the measure is refused",
        )?;
        let again = kit.declare("declared again by a new row", Declare::Measure(holds_declaration(spare)?)).await?;
        ok(kit.start_in(open.clone(),spare, text_fact(name, "z")?).await?.0, "declared again, a unit holds value in it")?;
        denied(
            kit.writer.apply(kit.ends_measure(measure_ending_of(&again, 1)?)?).await,
            &cause(DeclarationRefusal::MeasureDeclarationInUse),
            "and the new declaration is held in turn",
        )?;
        let ended: Vec<MeasureEndRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, Ends::Measure).await?;
        let declared: Vec<MeasureRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, MeasureColumn::Table).await?;
        if ended.len() == 1 && declared.iter().any(|row| row.tx() == spare_declaration.transaction()) {
            Ok(())
        } else {
            Err(Failure::unequal("the ends stored, one new row, and the declaration it names, which stays", &(1_i32, spare_declaration.transaction()), &(&ended, &declared)))
        }
    })
}

#[test]
fn concurrent_a_start_racing_the_end_of_the_measure_it_holds_value_in_in_twenty_rounds_one_wins_never_both() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let open = World::sides(true, true);
        let name = Kit::attribute();
        let _name_ending = kit.takes(name, TEXT).await?;
        let mut orders = (0_u32, 0_u32);
        for round in 0_i32..20_i32 {
            let (measure, ending) = kit.measures().await?;
            let unit = kit.began_in(open.clone(),text_fact(name, "x")?).await?;
            let start = kit.owes_in(unit, measure)?;
            let outcomes = together(&kit.writer, vec![start, kit.ends_measure(ending.clone())?.into()]).await?;
            let (Some(started), Some(ended)) = (outcomes.first(), outcomes.get(1)) else {
                return Err(Failure::unequal("the outcomes of two commands sent at once", &2, &outcomes));
            };
            if took(started) && caused(ended, &cause(DeclarationRefusal::MeasureDeclarationInUse)) {
                orders.0 = orders.0.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else if caused(started, &cause(DeclarationRefusal::MeasureNotDeclared)) && took(ended) {
                orders.1 = orders.1.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else {
                return Err(Failure::unequal("the start and the end", "one applied and one refused", &outcomes).within(&("round", round)));
            }
        }
        if orders.0.checked_add(orders.1) == Some(20) { Ok(()) } else { Err(Failure::unequal("the rounds in each order, 20 in all", &20_i32, &orders)) }
    })
}

#[test]
fn concurrent_a_retraction_racing_the_declaration_of_its_attribute_in_twenty_rounds_never_leaves_a_row_beside_a_refusal() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let base = Kit::attribute();
        let _base_ending = kit.takes(base, TEXT).await?;
        let (start, unit) = kit.start_of(text_fact(base, "a unit")?)?;
        ok(kit.writer.apply(start).await, "a unit")?;
        let mut orders = (0_u32, 0_u32);
        for round in 0_i32..20_i32 {
            let field = Kit::attribute();
            let before = count(&kit.lane.walls, &kit.writer, FactColumn::Table).await?;
            let declaring = kit.declaring("declares", Declare::Fact(takes_declaration(field, TEXT)?))?;
            let outcomes = together(&kit.writer, vec![kit.states(unit, retraction(field, "x")?)?, declaring.into()]).await?;
            let (Some(taking_back), Some(declaration)) = (outcomes.first(), outcomes.get(1)) else {
                return Err(Failure::unequal("the outcomes of two commands sent at once", &2, &outcomes));
            };
            let rows_now = count(&kit.lane.walls, &kit.writer, FactColumn::Table).await?;
            if !took(declaration) {
                return Err(Failure::unequal("the declaration of two commands sent at once", "applied", &outcomes).within(&("round", round)));
            }
            // Declared first: the field was never stated, so its retraction changes nothing (rule 1, JG512). Retraction
            // first: the field is not declared (JG056). Either refusal leaves no row.
            if caused(taking_back, &Cause::Transaction(TransactionRefusal::ChangesNothing)) && rows_now == before {
                orders.0 = orders.0.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else if caused(taking_back, &cause(DeclarationRefusal::AttributeNotDeclared)) && rows_now == before {
                orders.1 = orders.1.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else {
                return Err(Failure::unequal("the fact rows, and the retraction refused", &before, &(rows_now, &outcomes)).within(&("round", round)));
            }
        }
        if orders.0.checked_add(orders.1) == Some(20) { Ok(()) } else { Err(Failure::unequal("the rounds in each order, 20 in all", &20_i32, &orders)) }
    })
}

#[test]
fn concurrent_a_retraction_racing_the_end_of_its_declaration_in_twenty_rounds_one_order_or_the_other() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let mut orders = (0_u32, 0_u32);
        for round in 0_i32..20_i32 {
            let field = Kit::attribute();
            let field_ending = kit.takes(field, TEXT).await?;
            let (start, unit) = kit.start_of(text_fact(field, "x")?)?;
            ok(kit.writer.apply(start).await, "a unit that holds a current fact")?;
            let outcomes = together(&kit.writer, vec![kit.states(unit, retraction(field, "x")?)?, kit.ends(field_ending)?.into()]).await?;
            let (Some(taking_back), Some(end)) = (outcomes.first(), outcomes.get(1)) else {
                return Err(Failure::unequal("the outcomes of two commands sent at once", &2, &outcomes));
            };
            if took(taking_back) && took(end) {
                orders.0 = orders.0.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else if took(taking_back) && caused(end, &cause(DeclarationRefusal::DeclarationInUse)) {
                orders.1 = orders.1.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else {
                return Err(Failure::unequal("the retraction and the end", "both applied, or the end refused DeclarationInUse", &outcomes).within(&("round", round)));
            }
        }
        if orders.0.checked_add(orders.1) == Some(20) { Ok(()) } else { Err(Failure::unequal("the rounds in each order, 20 in all", &20_i32, &orders)) }
    })
}

#[test]
fn correct_each_refusal_of_a_declaration_has_its_own_code_beside_the_case_it_accepts() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let name_ending = kit.takes(name, TEXT).await?;
        denied(
            kit.writer.apply(kit.declaring("again", Declare::Fact(takes_declaration(name, FLAG)?))?).await,
            &cause(DeclarationRefusal::AttributeAlreadyDeclared),
            "the same attribute twice",
        )?;
        ok(
            kit.writer.apply(kit.declaring("no unit", Declare::Fact(takes_declaration(id::issue(), TEXT)?))?).await,
            "an attribute that names no unit is declared: an attribute is no unit (founder-rulings.md#fact-and-unit)",
        )?;
        let missing = Ending::parse(&id::issue().to_string(), 1)?;
        denied(kit.writer.apply(kit.ends(missing)?).await, &cause(DeclarationRefusal::DeclarationUnknown), "an end of a declaration no row holds")?;
        ok(kit.writer.apply(kit.ends(name_ending.clone())?).await, "an end of a declaration that stands")?;
        denied(kit.writer.apply(kit.ends(name_ending.clone())?).await, &cause(DeclarationRefusal::DeclarationEnded), "an end of a declaration ended already")?;
        let fresh = Kit::attribute();
        ok(
            kit.writer.apply(kit.declaring("the same declaration alone", Declare::Fact(takes_declaration(fresh, TEXT)?))?).await,
            "the same declaration, alone, is applied",
        )?;
        Ok(())
    })
}

#[test]
fn correct_a_measure_is_declared_and_stored_as_stated() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let measure = measure::issue();
        let asked = holds_declaration(measure)?;
        let done = kit.declare("declares a measure", Declare::Measure(asked)).await?;
        let all: Vec<MeasureRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, MeasureColumn::Table).await?;
        let held: Vec<&MeasureRow<base::mark::Read>> = all.iter().filter(|row| row.measure() == asked).collect();
        match held.as_slice() {
            [row] if row.tx() == done.transaction() && row.line() == line::FIRST => Ok(()),
            other => Err(Failure::unequal("the stored declaration, the one stated", &(done.transaction(), line::FIRST), other)),
        }
    })
}

#[test]
fn immutable_a_declaration_is_never_changed_an_end_is_a_new_row_and_nothing_is_removed() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let ending = kit.takes(name, TEXT).await?;
        let declared_before: Vec<FactDeclarationRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?;
        ok(kit.writer.apply(kit.ends(ending.clone())?).await, "the end")?;
        let declared_after: Vec<FactDeclarationRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?;
        let ends: Vec<FactEndRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, Ends::Fact).await?;
        if declared_before != declared_after {
            return Err(Failure::unequal("the declarations after an end", &declared_before, &declared_after));
        }
        match ends.as_slice() {
            [end] if end.ends() == ending => Ok(()),
            other => Err(Failure::unequal("the end, one new row naming the declaration", &ending, other)),
        }
    })
}

#[test]
fn ssot_what_stands_is_read_from_the_declaration_rows_and_the_end_rows() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let first = kit.takes(name, TEXT).await?;
        ok(kit.writer.apply(kit.ends(first)?).await, "the end")?;
        let _second = kit.takes(name, FLAG).await?;
        let declared: Vec<FactDeclarationRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?;
        let ends: Vec<FactEndRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, Ends::Fact).await?;
        if declared.len() != 3 || ends.len() != 1 {
            // The first command's declaration and two more; a copy of what stands would be a row more.
            return Err(Failure::unequal("the declarations and the ends stored", &(3, 1), &(declared.len(), ends.len())));
        }
        let starting = kit.starting_of(flag_fact(name, true)?)?;
        let unit = starting.unit();
        ok(kit.writer.apply(kit.sends(&starting)?).await, "the second declaration, a flag, is the one that stands")?;
        denied(
            kit.writer.apply(kit.sends(&starting)?).await,
            &Cause::Record(RecordRefusal::UnitAlreadyStarted),
            "a unit starts once",
        )?;
        denied(
            kit.writer.apply(kit.states(unit, text_fact(name, "x")?)?).await,
            &cause(DeclarationRefusal::ValueTypeMismatch),
            "the first declaration, ended, no longer decides the type",
        )
    })
}

#[test]
fn enforced_another_wall_reads_none_of_a_walls_declarations_and_its_own_declaration_works_beside_the_refusal() -> Result<(), Failure> {
    run(async {
        let (mut a, mut b) = (world(), world());
        let lane = lane().await?;
        let writer_a = lane.found(&mut a, Clock::System).await?;
        let writer_b = lane.found(&mut b, Clock::System).await?;
        (a.wall, b.wall) = (writer_a.wall(), writer_b.wall());
        a.boot(&writer_a).await?;
        b.boot(&writer_b).await?;
        let name_a = Kit::attribute();
        ok(
            writer_a.apply(a.declaring("an attribute of wall a")?.declaring(Declare::Fact(takes_declaration(name_a, TEXT)?))).await,
            "wall a declares an attribute",
        )?;
        let starting = b.valued_start(World::sides(true, true))?.stating(b.active()?).stating(text_fact(name_a, "x")?);
        denied(
            writer_b.apply(b.command("a unit stating wall a's attribute", Vec::new())?.starting(starting.clone())).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "wall b states an attribute that only wall a declares",
        )?;
        ok(
            writer_b.apply(b.declaring("its own attribute")?.declaring(Declare::Fact(takes_declaration(name_a, TEXT)?))).await,
            "wall b declares an attribute of its own",
        )?;
        b.names_attribute(&lane.walls, &writer_b, &takes_declaration(name_a, TEXT)?).await?;
        let starting = b.valued_start(World::sides(true, true))?.stating(b.active()?).stating(text_fact(name_a, "x")?);
        ok(writer_b.apply(b.command("a unit stating it", Vec::new())?.starting(starting)).await, "and its unit states it")?;
        let declared_a: Vec<FactDeclarationRow<base::mark::Read>> = rows(&lane.walls, &writer_a, FactDeclarationColumn::Table).await?;
        let declared_b: Vec<FactDeclarationRow<base::mark::Read>> = rows(&lane.walls, &writer_b, FactDeclarationColumn::Table).await?;
        let in_a = declared_a.iter().filter(|row| row.wall() == a.wall).count();
        let in_b = declared_b.iter().filter(|row| row.wall() == b.wall).count();
        if in_a == 2 && in_b == 2 && declared_a.len() == 2 && declared_b.len() == 2 {
            Ok(())
        } else {
            Err(Failure::unequal("the attribute declarations of wall a and wall b, the first command's and one each, and those each wall reads", &(2_i32, 2_i32, 2_i32, 2_i32), &(in_a, in_b, declared_a.len(), declared_b.len())))
        }
    })
}

#[test]
fn atomic_a_command_with_a_refused_declaration_leaves_none_of_its_rows_and_one_refusal() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, again) = (Kit::attribute(), Kit::attribute());
        let command = kit
            .declaring("an attribute then the same attribute again", Declare::Fact(takes_declaration(again, TEXT)?))?
            .declaring(Declare::Fact(takes_declaration(name, TEXT)?))
            .declaring(Declare::Fact(takes_declaration(again, FLAG)?));
        let before = (count(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?, count(&kit.lane.walls, &kit.writer, Column::Table).await?);
        let refusal = refused(kit.writer.apply(command).await, &cause(DeclarationRefusal::AttributeAlreadyDeclared), "the third declaration")?;
        let after = (count(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?, count(&kit.lane.walls, &kit.writer, Column::Table).await?);
        let wanted = (before.0, before.1.checked_add(1).ok_or(Failure::overflow("a count of transactions"))?);
        if after != wanted {
            return Err(Failure::unequal("the declarations and transactions after a refused command, its refusal the one more", &wanted, &after));
        }
        let held: Vec<Header<Cause, base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, Column::Table).await?;
        let recorded = held.iter().find(|header| header.id() == refusal.transaction());
        match recorded {
            Some(header) if header.outcome() == transaction::outcome::Outcome::<Cause>::Refused(cause(DeclarationRefusal::AttributeAlreadyDeclared)) => Ok(()),
            other => Err(Failure::unrefused(&DeclarationRefusal::AttributeAlreadyDeclared, &other).within("the one record of the command")),
        }?;
        ok(kit.writer.apply(kit.declaring("the attribute alone", Declare::Fact(takes_declaration(again, TEXT)?))?).await, "the attribute is free to be declared")
    })
}

/// A command and where it came from, sent from a task once its gate opens.
async fn together(writer: &Writer, commands: Vec<Command>) -> Result<Vec<Outcome>, Failure> {
    let gate = Arc::new(Barrier::new(commands.len()));
    let mut handles = Vec::new();
    for command in commands {
        let (writer, gate) = (writer.clone(), Arc::clone(&gate));
        handles.push(tokio::spawn(async move {
            let _leader = gate.wait().await;
            writer.apply(command).await
        }));
    }
    let mut outcomes = Vec::new();
    for handle in handles {
        outcomes.push(handle.await??);
    }
    Ok(outcomes)
}

fn caused(outcome: &Outcome, want: &Cause) -> bool {
    matches!(outcome, Outcome::Refused(done) if done.cause() == *want)
}

fn took(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Applied(_))
}

#[test]
fn concurrent_two_callers_declaring_one_attribute_at_once_in_twenty_rounds_one_wins_never_both() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        for round in 0_i32..20_i32 {
            let name = Kit::attribute();
            let ask = || kit.declaring("declares", Declare::Fact(takes_declaration(name, TEXT)?));
            let outcomes = together(&kit.writer, vec![ask()?.into(), ask()?.into()]).await?;
            let won = outcomes.iter().filter(|outcome| took(outcome)).count();
            let lost = outcomes.iter().filter(|outcome| caused(outcome, &cause(DeclarationRefusal::AttributeAlreadyDeclared))).count();
            if won != 1 || lost != 1 {
                return Err(Failure::unequal("the commands declared and refused JG059", &(1, 1), &(won, lost)).within(&("round", round)));
            }
        }
        let declared: Vec<FactDeclarationRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?;
        if declared.len() == 21 { Ok(()) } else { Err(Failure::unequal("the declarations that stand, the first command's one and 20", &21_i32, &declared.len())) }
    })
}

#[test]
fn concurrent_a_fact_racing_the_end_of_its_declaration_in_twenty_rounds_one_wins_never_both() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let base = Kit::attribute();
        let _base_ending = kit.takes(base, TEXT).await?;
        let (start, unit) = kit.start_of(text_fact(base, "a unit")?)?;
        ok(kit.writer.apply(start).await, "a unit")?;
        let mut orders = (0_u32, 0_u32);
        for round in 0_i32..20_i32 {
            let field = Kit::attribute();
            let field_ending = kit.takes(field, TEXT).await?;
            let outcomes = together(&kit.writer, vec![kit.states(unit, text_fact(field, "x")?)?, kit.ends(field_ending)?.into()]).await?;
            let (Some(fact), Some(end)) = (outcomes.first(), outcomes.get(1)) else {
                return Err(Failure::unequal("the outcomes of two commands sent at once", &2, &outcomes));
            };
            if took(fact) && caused(end, &cause(DeclarationRefusal::DeclarationInUse)) {
                orders.0 = orders.0.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else if caused(fact, &cause(DeclarationRefusal::AttributeNotDeclared)) && took(end) {
                orders.1 = orders.1.checked_add(1).ok_or(Failure::overflow("a count of rounds"))?;
            } else {
                return Err(Failure::unequal("the fact and the end", "one applied and one refused", &outcomes).within(&("round", round)));
            }
        }
        if orders.0.checked_add(orders.1) == Some(20) { Ok(()) } else { Err(Failure::unequal("the rounds in each order, 20 in all", &20_i32, &orders)) }
    })
}

#[test]
fn concurrent_two_callers_ending_one_declaration_at_once_in_twenty_rounds_one_wins_never_both() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        for round in 0_i32..20_i32 {
            let name = Kit::attribute();
            let ending = kit.takes(name, TEXT).await?;
            let outcomes = together(&kit.writer, vec![kit.ends(ending.clone())?.into(), kit.ends(ending.clone())?.into()]).await?;
            let won = outcomes.iter().filter(|outcome| took(outcome)).count();
            let lost = outcomes.iter().filter(|outcome| caused(outcome, &cause(DeclarationRefusal::DeclarationEnded))).count();
            if won != 1 || lost != 1 {
                return Err(Failure::unequal("the ends applied and refused JG063", &(1, 1), &(won, lost)).within(&("round", round)));
            }
        }
        let ends: Vec<FactEndRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, Ends::Fact).await?;
        if ends.len() == 20 { Ok(()) } else { Err(Failure::unequal("the ends stored", &20_i32, &ends.len())) }
    })
}

/// Every declaration table of a database, each row printed and sorted, so two databases compare by what they hold.
async fn declarations_of(lane: &Lane, writer: &Writer) -> Result<Vec<Vec<String>>, Failure> {
    fn sorted<S: std::fmt::Debug>(held: &[S]) -> Vec<String> {
        let mut shown_rows: Vec<String> = held.iter().map(|row| format!("{row:?}")).collect();
        shown_rows.sort();
        shown_rows
    }
    Ok(vec![
        sorted(&rows::<FactDeclarationRow<base::mark::Read>>(&lane.walls, writer, FactDeclarationColumn::Table).await?),
        sorted(&rows::<FactEndRow<base::mark::Read>>(&lane.walls, writer, Ends::Fact).await?),
        sorted(&rows::<MeasureRow<base::mark::Read>>(&lane.walls, writer, MeasureColumn::Table).await?),
        sorted(&rows::<MeasureEndRow<base::mark::Read>>(&lane.walls, writer, Ends::Measure).await?),
    ])
}

/// Commands whose outcome depends on order: a fact needs its declaration, an end needs no fact, a declaration is made once.
async fn scenario(world: &World) -> Result<Vec<Command>, Failure> {
    let (name, nick) = (Kit::attribute(), Kit::attribute());
    let open = World::sides(true, true);
    let declare = |what: &str, declaration: Declare| -> Result<DeclaringCommand, Failure> { Ok(world.declaring(what)?.declaring(declaration)) };
    let takes_name = declare("name", Declare::Fact(takes_declaration(name, TEXT)?))?;
    let takes_nick = declare("nick", Declare::Fact(takes_declaration(nick, TEXT)?))?;
    let (name_ending, nick_ending) = (
        Ending::parse(&takes_name.transaction().to_string(), 1)?,
        Ending::parse(&takes_nick.transaction().to_string(), 1)?,
    );
    let (names_name, names_nick) = (world.names_by_acts(&takes_declaration(name, TEXT)?).await?, world.names_by_acts(&takes_declaration(nick, TEXT)?).await?);
    let start = world.valued_start(open)?.stating(world.active()?).stating(text_fact(name, "a name")?);
    let unit = start.unit();
    let state = |fact: FactAsk| -> Result<Command, Failure> { Ok(world.command("states", Vec::new())?.changing(Changing::new(unit).stating(fact))) };
    let ends = |what: &str, ending: Ending| -> Result<Command, Failure> { Ok(world.declaring(what)?.ending(End::Fact(ending)).into()) };
    let mut commands: Vec<Command> = vec![world.bootstrap()?.into(), takes_name.clone().into()];
    commands.extend(names_name);
    commands.push(takes_nick.into());
    commands.extend(names_nick);
    commands.extend(vec![
        world.command("a unit", Vec::new())?.starting(start),
        state(text_fact(nick, "n")?)?,
        state(flag_fact(nick, true)?)?,
        ends("ends the name's", name_ending.clone())?,
        state(retraction(name, "a name")?)?,
        ends("ends the name's", name_ending.clone())?,
        ends("ends the name's", name_ending.clone())?,
        ends("ends the nick's", nick_ending)?,
        state(text_fact(nick, "again")?)?,
        declare("nick", Declare::Fact(takes_declaration(nick, TEXT)?))?.into(),
    ]);
    Ok(commands)
}

async fn applied_by(lane: &Lane, writer: &Writer, commands: &[Command]) -> Result<(Vec<Outcome>, Image, Vec<Vec<String>>), Failure> {
    let mut outcomes = Vec::new();
    for command in commands {
        outcomes.push(writer.apply(command.clone()).await?);
    }
    Ok((outcomes, image(&lane.walls, writer).await?, declarations_of(lane, writer).await?))
}

/// The commands on a second database, under the first one's key service, of the wall `by` records, its writer founded again
/// on `clock`.
async fn replayed(first: &Lane, world: &World, by: &Header<Cause, base::mark::Read>, commands: &[Command], clock: Clock) -> Result<(Vec<Outcome>, Image, Vec<Vec<String>>), Failure> {
    let lane = first.sharing().await?;
    let writer = lane.refound(world, by, clock).await?;
    applied_by(&lane, &writer, commands).await
}

/// The times a replay of the wall takes: the founding act's first, then the commands'.
fn times(world: &World, outcomes: &[Outcome]) -> Result<Vec<Outcome>, Failure> {
    let mut every = vec![world.founded()?];
    every.extend(outcomes.iter().cloned());
    every
        .iter()
        .map(|outcome| match outcome {
            Outcome::Applied(_done) => Ok(outcome.clone()),
            Outcome::Refused(_done) => Ok(outcome.clone()),
            Outcome::Repeated(_done) => Ok(outcome.clone()),
            Outcome::Unproven(refusal) => Err(Failure::from(refusal.clone()).within("an unproven trigger in the scenario")),
        })
        .collect()
}

#[test]
fn deterministic_declarations_and_facts_in_the_same_order_give_the_same_rows_and_in_reverse_other_rows() -> Result<(), Failure> {
    run(async {
        let mut world = world();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let commands = scenario(&world).await?;
        let (first_outcomes, first, first_declared) = applied_by(&lane, &writer, &commands).await?;
        let by = recorded(&lane.walls, &writer).await?;
        let (second_outcomes, second, second_declared) = replayed(&lane, &world, &by, &commands, Clock::Replay(times(&world, &first_outcomes)?)).await?;
        if first_outcomes != second_outcomes || first != second || first_declared != second_declared {
            return Err(Failure::unequal("the answers, rows and declarations of a second database", &(&first_outcomes, &first, &first_declared), &(&second_outcomes, &second, &second_declared)));
        }
        let wanted = [
            cause(DeclarationRefusal::ValueTypeMismatch),
            cause(DeclarationRefusal::DeclarationInUse),
            cause(DeclarationRefusal::DeclarationEnded),
            cause(DeclarationRefusal::AttributeAlreadyDeclared),
        ];
        let refusals: Vec<Cause> = first_outcomes
            .iter()
            .filter_map(|outcome| match outcome {
                Outcome::Refused(done) => Some(done.cause()),
                Outcome::Repeated(done) => Some(done.cause()),
                Outcome::Applied(_) | Outcome::Unproven(_) => None,
            })
            .collect();
        if !wanted.iter().all(|one| refusals.contains(one)) {
            return Err(Failure::unequal("the refusals the scenario reaches, each wanted among them", &wanted, &refusals));
        }
        let Some((first_command, rest)) = commands.split_first() else {
            return Err(Failure::missing("command", "the scenario"));
        };
        let mut reversed = rest.to_vec();
        reversed.reverse();
        reversed.insert(0, first_command.clone());
        let (backwards, other, other_declared) = replayed(&lane, &world, &by, &reversed, Clock::Replay(times(&world, &first_outcomes)?)).await?;
        let differing = first_outcomes.iter().skip(1).rev().zip(backwards.iter().skip(1)).filter(|(forward, back)| forward != back).count();
        if (first != other || first_declared != other_declared) && differing > 0 {
            Ok(())
        } else {
            Err(Failure::unequal("the answers that differ in the reverse order, with other rows, so the test sees order", "at least one", &(differing, &other, &other_declared)))
        }
    })
}

// The checks below were the atom's (crates/atoms/tests/declaration/bars.rs and facts.rs), which built declaration and end
// rows by hand. A row is made only by the engine ("no direct row write. go through engine", founder-rulings.md#no-sql-and-strict-code), so each
// runs here through the engine's typed path, with its claim, its refusals and its name.

/// The declaration of `attribute` as a text of 1 to 12 letters (`TEXT`) or as a yes only (`FLAG`).
fn fact_declaration(attribute: Uuid, fact_type: i64) -> Result<FactDeclaration, Failure> {
    let stated = if fact_type == TEXT { StatedLimits::text(1, 12, letter()?) } else { StatedLimits::spanned(&base::fact::FactType::from_number(fact_type)?, 1, 1)? };
    Ok(FactDeclaration::parse(&attribute.to_string(), &stated)?)
}

/// An end stated from outside text naming line 0 is refused by the record unit before it reaches the engine.
fn line_zero_refused(tx: Uuid) -> Result<(), Failure> {
    match Ending::parse(&tx.to_string(), 0) {
        Err(DeclarationRefusal::Record(RecordRefusal::LineBelowOne)) => Ok(()),
        other => Err(Failure::unrefused(&RecordRefusal::LineBelowOne, &other).within("line 0")),
    }
}

#[test]
fn correct_a_fact_states_what_a_declaration_stands_for_and_no_more() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, weight) = (Kit::attribute(), Kit::attribute());
        let both = kit
            .declaring("declares a name and a weight", Declare::Fact(fact_declaration(name, TEXT)?))?
            .declaring(Declare::Fact(fact_declaration(weight, FLAG)?));
        ok(kit.writer.apply(both).await, "a name and a weight are declared")?;
        kit.world.names_attribute(&kit.lane.walls, &kit.writer, &fact_declaration(name, TEXT)?).await?;
        kit.world.names_attribute(&kit.lane.walls, &kit.writer, &fact_declaration(weight, FLAG)?).await?;
        let starting = kit.starting_of(text_fact(name, "aname")?)?.stating(flag_fact(weight, true)?);
        let unit = starting.unit();
        ok(kit.writer.apply(kit.sends(&starting)?).await, "a name and a weight, each as declared, are stated")?;
        denied(
            kit.writer.apply(kit.states(unit, text_fact(Kit::attribute(), "x")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "an attribute no declaration stands for",
        )?;
        denied(kit.writer.apply(kit.states(unit, text_fact(weight, "x")?)?).await, &cause(DeclarationRefusal::ValueTypeMismatch), "a value of another type")
    })
}

#[test]
fn correct_a_retraction_is_held_to_the_declarations_as_an_assertion_is() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let done = kit.declare("declares a name", Declare::Fact(fact_declaration(name, TEXT)?)).await?;
        let (start, unit) = kit.start_of(text_fact(name, "x")?)?;
        ok(kit.writer.apply(start).await, "a unit states the name")?;
        ok(kit.writer.apply(kit.states(unit, retraction(name, "x")?)?).await, "a retraction of the declared attribute is taken")?;
        denied(
            kit.writer.apply(kit.states(unit, retraction(Kit::attribute(), "x")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "an attribute no declaration stands for",
        )?;
        ok(kit.writer.apply(kit.ends(ending_of(&done, 1)?)?).await, "the declaration is ended")?;
        denied(
            kit.writer.apply(kit.states(unit, retraction(name, "x")?)?).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "an attribute whose declaration was ended",
        )
    })
}

#[test]
fn correct_a_declaration_an_end_names_no_longer_stands() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let done = kit.declare("declares a name", Declare::Fact(fact_declaration(name, TEXT)?)).await?;
        let (start, unit) = kit.start_of(text_fact(name, "x")?)?;
        ok(kit.writer.apply(start).await, "a fact of the declared attribute is taken")?;
        ok(kit.writer.apply(kit.states(unit, retraction(name, "x")?)?).await, "and taken back, so no unit holds it")?;
        ok(kit.writer.apply(kit.ends(ending_of(&done, 1)?)?).await, "the declaration is ended")?;
        denied(
            kit.writer.apply(kit.start_of(text_fact(name, "x")?)?.0).await,
            &cause(DeclarationRefusal::AttributeNotDeclared),
            "an attribute whose declaration was ended",
        )
    })
}

#[test]
fn correct_an_end_names_a_declaration_that_exists_and_stands() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let name = Kit::attribute();
        let done = kit.declare("declares a name", Declare::Fact(fact_declaration(name, TEXT)?)).await?;
        let missing = Ending::parse(&id::issue().to_string(), 1)?;
        denied(kit.writer.apply(kit.ends(missing)?).await, &cause(DeclarationRefusal::DeclarationUnknown), "a declaration no row holds")?;
        denied(
            kit.writer.apply(kit.ends(ending_of(&done, 2)?)?).await,
            &cause(DeclarationRefusal::DeclarationUnknown),
            "a line the transaction did not declare",
        )?;
        let right = ending_of(&done, 1)?;
        ok(kit.writer.apply(kit.ends(right.clone())?).await, "an end of the declaration that stands")?;
        denied(kit.writer.apply(kit.ends(right.clone())?).await, &cause(DeclarationRefusal::DeclarationEnded), "a declaration ended already")?;
        line_zero_refused(done.transaction())
    })
}

#[test]
fn correct_a_wall_declares_an_attribute_once_while_it_stands() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let (name, other) = (Kit::attribute(), Kit::attribute());
        ok(kit.writer.apply(kit.declaring("declares a name", Declare::Fact(fact_declaration(name, TEXT)?))?).await, "a name is declared")?;
        denied(
            kit.writer.apply(kit.declaring("again", Declare::Fact(fact_declaration(name, FLAG)?))?).await,
            &cause(DeclarationRefusal::AttributeAlreadyDeclared),
            "the same attribute twice",
        )?;
        ok(kit.writer.apply(kit.declaring("another", Declare::Fact(fact_declaration(other, FLAG)?))?).await, "another attribute")
    })
}

#[test]
fn correct_a_unit_holds_value_only_in_a_measure_a_declaration_stands_for() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let open = World::sides(true, true);
        let name = Kit::attribute();
        let _name_ending = kit.takes(name, TEXT).await?;
        let (money, goods) = (measure::issue(), measure::issue());
        let both = kit
            .declaring("declares money and goods", Declare::Measure(holds_declaration(money)?))?
            .declaring(Declare::Measure(holds_declaration(goods)?));
        ok(kit.writer.apply(both).await, "two measures are declared")?;
        kit.world.names_measure(&kit.lane.walls, &kit.writer, money).await?;
        kit.world.names_measure(&kit.lane.walls, &kit.writer, goods).await?;
        ok(kit.start_in(open.clone(),money, text_fact(name, "a")?).await?.0, "a unit holds value in money")?;
        ok(kit.start_in(open.clone(),goods, text_fact(name, "b")?).await?.0, "a unit holds value in goods")?;
        denied(
            kit.start_in(open.clone(),measure::issue(), text_fact(name, "c")?).await?.0,
            &cause(DeclarationRefusal::MeasureNotDeclared),
            "a line in a measure no declaration stands for",
        )
    })
}

#[test]
fn correct_a_measure_declaration_an_end_names_no_longer_stands_and_is_declared_once_while_it_does() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let open = World::sides(true, true);
        let name = Kit::attribute();
        let _name_ending = kit.takes(name, TEXT).await?;
        let money = measure::issue();
        let done = kit.declare("declares money", Declare::Measure(holds_declaration(money)?)).await?;
        denied(
            kit.writer.apply(kit.declaring("again", Declare::Measure(holds_declaration(money)?))?).await,
            &cause(DeclarationRefusal::MeasureAlreadyDeclared),
            "the same measure twice",
        )?;
        ok(kit.writer.apply(kit.declaring("another", Declare::Measure(holds_declaration(measure::issue())?))?).await, "another measure")?;
        let missing = Ending::parse(&id::issue().to_string(), 1)?;
        denied(kit.writer.apply(kit.ends_measure(missing)?).await, &cause(DeclarationRefusal::DeclarationUnknown), "a declaration no row holds")?;
        let ending = measure_ending_of(&done, 1)?;
        ok(kit.writer.apply(kit.ends_measure(ending.clone())?).await, "an end of the measure declaration that stands")?;
        denied(kit.writer.apply(kit.ends_measure(ending.clone())?).await, &cause(DeclarationRefusal::DeclarationEnded), "a declaration ended already")?;
        denied(
            kit.start_in(open.clone(),money, text_fact(name, "x")?).await?.0,
            &cause(DeclarationRefusal::MeasureNotDeclared),
            "a measure whose declaration was ended",
        )?;
        ok(kit.writer.apply(kit.declaring("money again", Declare::Measure(holds_declaration(money)?))?).await, "declared again once the end stands")?;
        ok(kit.start_in(open.clone(),money, text_fact(name, "y")?).await?.0, "a unit holds value in the measure that stands")?;
        line_zero_refused(done.transaction())
    })
}

#[test]
fn correct_a_stored_declaration_reads_back_with_its_limits() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let choices: &[&str] = &["open", "on hold", "closed"];
        let status = FactDeclaration::parse(&id::issue().to_string(), &StatedLimits::text_of(1, 10, engine::declaration::format::of([engine::declaration::fact::Class::Letter, engine::declaration::fact::Class::Space])?, choices))?;
        let quantity = FactDeclaration::parse(&id::issue().to_string(), &StatedLimits::number(-5, 5))?;
        let both = kit
            .declaring("declares a status and a quantity", Declare::Fact(status.clone()))?
            .declaring(Declare::Fact(quantity.clone()));
        let done = applied(kit.writer.apply(both).await, "a status and a quantity are declared")?;
        let stored: Vec<FactDeclarationRow<base::mark::Read>> = rows(&kit.lane.walls, &kit.writer, FactDeclarationColumn::Table).await?;
        for (want, at) in [(&status, 1), (&quantity, 2)] {
            match stored.iter().find(|row| row.tx() == done.transaction() && row.line() == at) {
                Some(row) if row.declaration() == want => {}
                other => return Err(Failure::unequal("the declaration read back", want, &other).within(&("line", at))),
            }
        }
        denied(
            kit.writer.apply(kit.declaring("again", Declare::Fact(status))?).await,
            &cause(DeclarationRefusal::AttributeAlreadyDeclared),
            "an attribute declared twice",
        )?;
        let table = <FactDeclarationRow>::table().to_string(sea_query::PostgresQueryBuilder);
        match [FactDeclarationColumn::Format, FactDeclarationColumn::Choices, FactDeclarationColumn::TextFormatted]
            .iter()
            .find(|column| !table.contains(sea_query::Iden::unquoted(*column)))
        {
            None => Ok(()),
            Some(column) => Err(Failure::missing("column of the table", &table).within(column)),
        }
    })
}
