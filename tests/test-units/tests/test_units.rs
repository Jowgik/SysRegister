//! The app of `docs/design/test-units.md` built as a developer builds one, through the engine's one typed door
//! (`engine::writer::Writer::apply`), on a database of its own on the Postgres `DATABASE_URL` names. The project wall declares one
//! Entity kind per row marked unit (its name from the row, its facts from the row's Facts, a state, and where the row holds value
//! its measures and its two sides) and a funding kind that declares every measure and both sides; the app's wall declares the same
//! facts and the measures, then moves to each kind (design.md 4.7). Every unit starts under the kind of its own row, with its facts
//! and, where it holds value, a line in each of its measures; the Agent kind is the kind of an agent only. Each kind changes a fact
//! and moves value within its sides; each good case stands beside a refusal asserted by its exact code. Each command begins its
//! own node (founder-rulings.md#transaction, answer 2) and each trigger carries a custom key of its own, since a value-moving ask
//! carries one (answer 4).
//! Tests use no assert macro (clippy.toml): each returns `Result<(), String>`, and a kind that fails is named with its cause
//! while every other kind still runs.

use unit::records::Stateful;
use base::blob;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use base::text;
use base::time;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::judge::Declared as Leg;
use engine::walls::{Anchor, Walls};
use record::fact::Stance;
use base::id as measure;
use record::path::Move;
use record::value::{Permit, Sides};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::collections::BTreeMap;
use std::future::Future;
use test_units::TestUnit;
use test_units::wall::{STATE, Wall, active, applied, permit, refused, shown, standing, widest};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};

fn run<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(shown)?;
    runtime.block_on(future)
}

/// The sealer whose key every wall of these tests is anchored to (`anchor`), and which signs the heads of the blocks a move carries
/// (`support::declared_by`).
fn sealer(wall: base::id::Uuid) -> sealer::signing::Sealer {
    sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// The anchor an engine resumes a wall against (design.md E5): no signed head is stored, so a wall opens as it was founded.
fn anchor() -> Anchor {
    // The key only: this sealer never signs, so any wall does.
    let key = sealer(base::id::Uuid::nil()).key();
    Anchor::new(std::sync::Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)
}

/// A database of its own on the server `DATABASE_URL` names, created, its walls connected under a key service of its own and
/// migrated.
async fn fresh() -> Result<Walls, String> {
    let base = std::env::var("DATABASE_URL").map_err(|failure| format!("DATABASE_URL is not set: {failure}"))?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
    let url = format!("{server}/kinds_{}", id::issue()).replace('-', "");
    Postgres::create_database(&url).await.map_err(shown)?;
    let walls = Walls::connect(&url, 4, engine::keys::empty(), anchor()).await.map_err(shown)?;
    walls.migrate().await.map_err(shown)?;
    Ok(walls)
}

/// One test unit as the project declared it: its row, the attributes the wall declared for its facts, and the kind version its
/// units start under.
struct Declared {
    kind: TestUnit,
    attributes: Vec<(Uuid, FactType)>,
    version: Version<Entity>,
}

/// The app: the project wall that declares the kinds, the wall of units that moved to them, and what the wall declared.
struct App {
    project: Wall,
    wall: Wall,
    kinds: Vec<Declared>,
    /// The kind of the units that give value to a kind's units: it declares every measure and both sides.
    funding: Version<Entity>,
    measures: BTreeMap<String, Uuid>,
}

fn at(micros: i64) -> Result<i64, String> {
    time::parse(micros).map_err(shown)
}

fn amount(minor: i64) -> Result<i64, String> {
    base::amount::parse_minor(minor).map_err(shown)
}

fn text(words: &str) -> Result<FactValue, String> {
    FactValue::text(text::parse(words).map_err(shown)?).map_err(shown)
}

/// The value a kind's fact starts with, by its type.
fn first_value(tag: FactType, name: &str) -> Result<FactValue, String> {
    match tag {
        FactType::Time => FactValue::time(at(1_700_000_000_000_000)?).map_err(shown),
        FactType::Amount => FactValue::amount(amount(100)?).map_err(shown),
        FactType::YesNo => Ok(FactValue::yes_no(true)),
        FactType::Text => text(name),
        FactType::Bytes => FactValue::bytes(blob::parse(&[1, 2, 3]).map_err(shown)?).map_err(shown),
        FactType::Number => Ok(FactValue::number(1)),
        FactType::Decimal => FactValue::decimal(100, 2).map_err(shown),
    }
}

/// Another value of the same type, so the change changes something.
fn second_value(tag: FactType) -> Result<FactValue, String> {
    match tag {
        FactType::Time => FactValue::time(at(1_700_000_000_000_001)?).map_err(shown),
        FactType::Amount => FactValue::amount(amount(101)?).map_err(shown),
        FactType::YesNo => Ok(FactValue::yes_no(false)),
        FactType::Text => text("changed"),
        FactType::Bytes => FactValue::bytes(blob::parse(&[4]).map_err(shown)?).map_err(shown),
        FactType::Number => Ok(FactValue::number(2)),
        FactType::Decimal => FactValue::decimal(101, 2).map_err(shown),
    }
}

/// A value of another type than `tag`.
fn wrong_value(tag: FactType) -> Result<FactValue, String> {
    match tag {
        FactType::Text => Ok(FactValue::yes_no(true)),
        FactType::Time | FactType::Amount | FactType::YesNo | FactType::Bytes | FactType::Number | FactType::Decimal => text("of another type"),
    }
}

/// The Entity kind of one row, as the project declares it: its state, one fact for each of the row's facts, and, where the row holds
/// value, its measures with the two sides the row gives. A row that holds no value declares no measure, so none of its units holds
/// value.
fn entity_kind(project: Uuid, row: &TestUnit, attributes: &[(Uuid, FactType)], measures: &BTreeMap<String, Uuid>) -> Result<Version<Entity>, String> {
    let mut body = Entity::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    for (attribute, _tag) in attributes {
        body = body.with(*attribute, Sensitivity::NotSensitive).map_err(shown)?;
    }
    if row.measures.is_empty() {
        if row.owe || row.hold {
            return Err(format!("row {} {}: it holds no value, yet its sides are not both no", row.number, row.name));
        }
    } else {
        body = body.valued(Sides::declare(permit(row.owe), permit(row.hold)));
        for name in &row.measures {
            let held = measures.get(name).ok_or_else(|| format!("row {} {}: the measure {name:?} was not issued", row.number, row.name))?;
            body = body.measuring(*held).map_err(shown)?;
        }
    }
    Ok(Shelf::<Entity>::of(project).declared(&row.name, body).map_err(shown)?.1)
}

/// The kind of the units that give value: every measure of the app and both sides. It is the app's own kind, no row's.
fn funding_kind(project: Uuid, measures: &BTreeMap<String, Uuid>) -> Result<Version<Entity>, String> {
    let mut body = Entity::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.valued(Sides::declare(Permit::Allowed, Permit::Allowed));
    for held in measures.values() {
        body = body.measuring(*held).map_err(shown)?;
    }
    Ok(Shelf::<Entity>::of(project).declared("funding", body).map_err(shown)?.1)
}

impl App {
    /// The project declares every kind, then a wall founded after it declares what its units state and hold and moves to each kind.
    async fn open() -> Result<Self, String> {
        let walls = fresh().await?;
        let project = Wall::found(&walls).await?;
        let wall = Wall::found_under(&walls, &project, &sealer(project.writer().wall())).await?;
        let mut measures = BTreeMap::new();
        let mut limits = Vec::new();
        let mut rows = Vec::new();
        for row in test_units::started_units()? {
            let attributes: Vec<(Uuid, FactType)> = row.facts.iter().map(|fact| (base::id::issue(), fact.tag.clone())).collect();
            limits.extend(attributes.iter().map(|(attribute, tag)| (*attribute, widest(tag.clone()))));
            for measure in &row.measures {
                if !measures.contains_key(measure) {
                    let _new = measures.insert(measure.clone(), measure::issue());
                }
            }
            rows.push((row, attributes));
        }
        let mut kinds = Vec::new();
        for (kind, attributes) in rows {
            let version = entity_kind(project.id(), &kind, &attributes, &measures)?;
            kinds.push(Declared { kind, attributes, version });
        }
        let funding = funding_kind(project.id(), &measures)?;
        project.declare(&limits, &[], "declares the facts the kinds describe").await?;
        let facts = standing(&limits)?;
        let sealer = sealer(project.writer().wall());
        let mut declaring = Vec::new();
        for each in &kinds {
            let act = project.carry(&Carried::declared(project.id(), &each.version, &facts).map_err(shown)?, &format!("declares the kind {}", each.kind.name)).await?;
            declaring.push(support::declared_by(&walls, project.writer(), act, &sealer).await?);
        }
        let funded = project.carry(&Carried::declared(project.id(), &funding, &facts).map_err(shown)?, "declares the funding kind").await?;
        let funding_declaring = support::declared_by(&walls, project.writer(), funded, &sealer).await?;
        let issued: Vec<Uuid> = measures.values().copied().collect();
        wall.declare(&limits, &issued, "declares what the units state and hold").await?;
        for (each, sealed) in kinds.iter().zip(declaring) {
            let _act = wall.carry(&Carried::moved(project.id(), &each.version, sealed, &facts).map_err(shown)?, &format!("moves to the kind {}", each.kind.name)).await?;
        }
        let _act = wall.carry(&Carried::moved(project.id(), &funding, funding_declaring, &facts).map_err(shown)?, "moves to the funding kind").await?;
        Ok(Self { project, wall, kinds, funding, measures })
    }

    /// The measures a kind's units hold value in, as the wall declared them; none for a kind that holds no value.
    fn measures_of(&self, kind: &TestUnit) -> Result<Vec<Uuid>, String> {
        kind.measures
            .iter()
            .map(|name| self.measures.get(name).copied().ok_or_else(|| format!("the measure {name:?} was not declared")))
            .collect()
    }

    /// A start of a unit of the kind of `declared`, stating every fact of its row, with the sides its kind declares: made from the
    /// typed kind version, so no sides are chosen and no kind is named by text.
    fn starting(&self, declared: &Declared) -> Result<Starting, String> {
        self.stating_row(declared, Starting::of_version(&declared.version).map_err(shown)?)
    }

    /// `starting` stating its state and every fact of the row of `declared`.
    fn stating_row(&self, declared: &Declared, starting: Starting) -> Result<Starting, String> {
        let mut starting = starting.stating(active()?);
        for (attribute, tag) in &declared.attributes {
            starting = starting.stating(FactAsk::new(*attribute, first_value(tag.clone(), &declared.kind.name)?, Stance::Assert));
        }
        Ok(starting)
    }

    /// A start of a unit of the funding kind: it states its state only and may owe and hold, in every measure.
    fn funding_start(&self) -> Result<Starting, String> {
        Ok(Starting::of_version(&self.funding).map_err(shown)?.stating(active()?))
    }

    /// A unit of the funding kind, started in a command of its own.
    async fn start_funding(&self) -> Result<Uuid, String> {
        let starting = self.funding_start()?;
        let unit = starting.unit();
        applied(self.wall.writer().apply(self.wall.command("starts a funding unit")?.starting(starting)).await, "a funding unit")?;
        Ok(unit)
    }

    /// A unit of the kind of `declared` started with every fact of its row and `minor` in each of its measures, given by a path from
    /// a funding unit started beside it, in a command of its own, the path being a second command (design.md, section 5: a holding
    /// changes only by a path; 4.2: a command holds one primitive): no path for a kind that holds no value
    /// (founder-rulings.md#atoms-and-units, 2026-11-12: value is no required property of a unit).
    async fn start(&self, declared: &Declared, minor: i64) -> Result<Uuid, String> {
        let starting = self.starting(declared)?;
        let unit = starting.unit();
        let mut moves = Vec::new();
        let source = self.funding_start()?;
        if minor != 0 {
            for measure in self.measures_of(&declared.kind)? {
                let leg = Leg::between(measure, source.unit(), &self.funding, unit, &declared.version).map_err(shown)?;
                moves.push(leg.moving(amount(minor)?).map_err(shown)?);
            }
        }
        let mut command = self.wall.command(&format!("starts a {}", declared.kind.name))?.starting(starting);
        if !moves.is_empty() {
            command = command.starting(source);
        }
        applied(self.wall.writer().apply(command).await, &format!("the start of a {}", declared.kind.name))?;
        if !moves.is_empty() {
            let given = self.wall.command_moving(&format!("gives a {} its value", declared.kind.name), moves)?;
            applied(self.wall.writer().apply(given).await, &format!("the value of a {}", declared.kind.name))?;
        }
        Ok(unit)
    }

    /// One command that takes `minor` from `giving` and gives it to `taking`, in `measure`: one path, built from the kind versions of the
    /// two units, which both declare the measure, so a kind that declares none is no leg (`Declared::between`).
    fn leg(&self, measure: Uuid, minor: i64, giving: (Uuid, &Version<Entity>), taking: (Uuid, &Version<Entity>)) -> Result<Command, String> {
        let leg = Leg::between(measure, giving.0, giving.1, taking.0, taking.1).map_err(shown)?;
        self.wall.command_moving("moves value between two units", vec![leg.moving(amount(minor)?).map_err(shown)?])
    }

    /// One command that takes `minor` from `giving` and gives it to `taking`, in `measure`: one path made by `Move::new`, for the
    /// refusals no typed leg can reach (a unit of a kind that declares no value, a measure the wall never declared or the kind does not
    /// declare). `Declared::between` yields none for each of these, so they are named for must-not-compile programs.
    fn movement(&self, measure: Uuid, minor: i64, giving: Uuid, taking: Uuid) -> Result<Command, String> {
        self.wall.command_moving("moves value between two units", vec![Move::declared(measure, amount(minor)?, giving, taking).map_err(shown)?])
    }
}

/// Run `each` on every kind, every kind run even after one fails, and fail with every failing kind named.
async fn every<'a, F, R>(app: &'a App, each: F) -> Result<(), String>
where
    F: Fn(&'a App, &'a Declared) -> R,
    R: Future<Output = Result<(), String>>,
{
    let mut failed = Vec::new();
    for declared in &app.kinds {
        if let Err(failure) = each(app, declared).await {
            failed.push(format!("{} {}: {failure}", declared.kind.number, declared.kind.name));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("{} of {} kinds of project {} failed:\n{}", failed.len(), app.kinds.len(), app.project.id(), failed.join("\n")))
    }
}

/// A kind's start and its fact change, beside a fact of another type, refused with JG060.
async fn fact_change(app: &App, declared: &Declared) -> Result<(), String> {
    let unit = app.start(declared, 0).await?;
    let (attribute, tag) = declared.attributes.first().ok_or_else(|| String::from("the kind has no fact"))?.clone();
    let good = Changing::new(unit).stating(FactAsk::new(attribute, second_value(tag.clone())?, Stance::Assert));
    applied(app.wall.writer().apply(app.wall.command("changes a fact")?.changing(good)).await, "a fact changed to a value of its type")?;
    let wrong = Changing::new(unit).stating(FactAsk::new(attribute, wrong_value(tag)?, Stance::Assert));
    refused(app.wall.writer().apply(app.wall.command("changes a fact")?.changing(wrong)).await, "JG060", "a fact of another type")
}

/// A kind's start of its own facts, beside a start under it stating a fact the wall declared for another kind, refused with JG1205:
/// a kind describes its own facts and no other.
async fn own_facts_only(app: &App, declared: &Declared) -> Result<(), String> {
    let _own = app.start(declared, 0).await?;
    let other = app.kinds.iter().find(|other| other.kind.number != declared.kind.number).ok_or_else(|| String::from("the app has one kind"))?;
    let (stranger, tag) = other.attributes.first().ok_or_else(|| String::from("the other kind has no fact"))?.clone();
    let starting = app.starting(declared)?.stating(FactAsk::new(stranger, first_value(tag, &other.kind.name)?, Stance::Assert));
    refused(app.wall.writer().apply(app.wall.command("a start stating another kind's fact")?.starting(starting)).await, "JG1205", "a fact of another kind")
}

/// A kind that holds no value: its units declare both sides refused, so a path to or from one is refused by its sides (JG313, JG312);
/// the same path between two funding units is applied. A unit declared to hold under a kind that declares no measure has no
/// start (`a-start-of-a-kind-version-takes-no-sides-of-its-own`, a must-not-compile program).
async fn no_value(app: &App, declared: &Declared) -> Result<(), String> {
    let measure = *app.measures.values().next().ok_or_else(|| String::from("the wall declared no measure"))?;
    let unit = app.start(declared, 0).await?;
    let (giver, taker) = (app.start_funding().await?, app.start_funding().await?);
    applied(app.wall.writer().apply(app.leg(measure, 1, (giver, &app.funding), (taker, &app.funding))?).await, "a path between two funding units in a measure the wall declared")?;
    refused(app.wall.writer().apply(app.movement(measure, 1, giver, unit)?).await, "JG313", "a path to a unit that may not hold")?;
    refused(app.wall.writer().apply(app.movement(measure, 1, unit, taker)?).await, "JG312", "a path from a unit that may not owe")?;
    Ok(())
}

/// A kind's value move between two of its units, within its sides, beside the refusals its sides and its measures give.
async fn value_move(app: &App, declared: &Declared) -> Result<(), String> {
    let kind = &declared.kind;
    if kind.measures.is_empty() {
        return no_value(app, declared).await;
    }
    let measures = app.measures_of(kind)?;
    let measure = *measures.first().ok_or_else(|| String::from("the kind has no measure"))?;
    let (giving, taking) = match (kind.owe, kind.hold) {
        (false, true) => {
            // It holds 10; 4 go, 6 are left: 7 more is one past what it holds, 6 is exactly that.
            let (giving, taking) = (app.start(declared, 10).await?, app.start(declared, 0).await?);
            applied(app.wall.writer().apply(app.leg(measure, 4, (giving, &declared.version), (taking, &declared.version))?).await, "4 of 10 moved")?;
            refused(app.wall.writer().apply(app.leg(measure, 7, (giving, &declared.version), (taking, &declared.version))?).await, "JG312", "7 from a holding of 6")?;
            applied(app.wall.writer().apply(app.leg(measure, 6, (giving, &declared.version), (taking, &declared.version))?).await, "6 from a holding of 6, to zero")?;
            (giving, taking)
        }
        (true, false) => {
            // It owes 10; 4 come back, it owes 6: 7 more is one past zero, 6 is exactly zero.
            let (owing, other) = (app.start(declared, -10).await?, app.start(declared, 0).await?);
            applied(app.wall.writer().apply(app.leg(measure, 4, (other, &declared.version), (owing, &declared.version))?).await, "4 of a debt of 10 paid")?;
            refused(app.wall.writer().apply(app.leg(measure, 7, (other, &declared.version), (owing, &declared.version))?).await, "JG313", "7 paid on a debt of 6")?;
            applied(app.wall.writer().apply(app.leg(measure, 6, (other, &declared.version), (owing, &declared.version))?).await, "6 paid on a debt of 6, to zero")?;
            (other, owing)
        }
        (true, true) => {
            let (giving, taking) = (app.start(declared, 0).await?, app.start(declared, 0).await?);
            applied(app.wall.writer().apply(app.leg(measure, 4, (giving, &declared.version), (taking, &declared.version))?).await, "4 moved, one unit owing")?;
            (giving, taking)
        }
        (false, false) => return Err(String::from("a kind with a measure that may neither owe nor hold can hold nothing")),
    };
    refused(app.wall.writer().apply(app.movement(measure::issue(), 4, giving, taking)?).await, "JG068", "4 in a measure never declared")?;
    // A measure the wall declared and the kind does not: the unit's own sides allow the leg (a holder takes 4, an owing unit takes
    // -4 as a debt), so the kind's measures are what refuse it.
    let other = app.measures.values().find(|held| !measures.contains(held)).copied().ok_or_else(|| String::from("every measure of the wall is the kind's"))?;
    let source = app.start_funding().await?;
    let minor = if kind.hold { 4 } else { -4 };
    refused(app.wall.writer().apply(app.movement(other, minor, source, taking)?).await, "JG1212", "a leg in a measure the wall declared and the kind does not")
}

#[test]
fn correct_every_kind_starts_with_its_facts_and_changes_one_and_a_fact_of_another_type_is_refused_jg060() -> Result<(), String> {
    run(async {
        let app = App::open().await?;
        every(&app, fact_change).await
    })
}

#[test]
fn correct_every_kind_moves_value_within_its_sides_and_a_move_past_them_is_refused() -> Result<(), String> {
    run(async {
        let app = App::open().await?;
        every(&app, value_move).await
    })
}

/// The strict side of every kind (JG1205): a kind describes the facts of its own row, and a fact declared beside them, the fact of
/// another kind, is refused in a start, beside the start of the kind's own facts.
#[test]
fn correct_a_start_stating_a_fact_another_kind_describes_is_refused_jg1205_for_every_kind() -> Result<(), String> {
    run(async {
        let app = App::open().await?;
        every(&app, own_facts_only).await
    })
}

/// The Agent kind is the kind of an agent: it describes its state and no fact of a row, so a start under it stating a row's fact is
/// refused with JG1205, beside the start of an agent that states its state only.
#[test]
fn correct_an_agent_describes_no_fact_of_a_row_and_a_start_stating_one_is_refused_jg1205() -> Result<(), String> {
    run(async {
        let app = App::open().await?;
        let first = app.kinds.first().ok_or_else(|| String::from("no kind"))?;
        let (attribute, tag) = first.attributes.first().ok_or_else(|| String::from("the kind has no fact"))?.clone();
        let agent = app.wall.agent_kind()?;
        let good = Starting::of_version(&agent).map_err(shown)?.stating(active()?);
        applied(app.wall.writer().apply(app.wall.command("starts an agent")?.starting(good)).await, "an agent that states its state")?;
        let bad = Starting::of_version(&agent).map_err(shown)?.stating(active()?).stating(FactAsk::new(attribute, first_value(tag, "a row's fact")?, Stance::Assert));
        refused(app.wall.writer().apply(app.wall.command("an agent stating a row's fact")?.starting(bad)).await, "JG1205", "an agent stating a fact of a row")
    })
}

/// An agent holds no value: its kind declares no measure, so a path to an agent unit, declared not to hold, is refused by its sides with JG313, beside the same path between two
/// funding units, which is applied.
#[test]
fn enforced_an_agent_holds_no_value_and_a_path_to_it_is_refused_jg313() -> Result<(), String> {
    run(async {
        let app = App::open().await?;
        let measure = *app.measures.values().next().ok_or_else(|| String::from("the wall declared no measure"))?;
        let (giver, taker) = (app.start_funding().await?, app.start_funding().await?);
        applied(app.wall.writer().apply(app.leg(measure, 1, (giver, &app.funding), (taker, &app.funding))?).await, "a path between two funding units")?;
        refused(app.wall.writer().apply(app.movement(measure, 1, giver, app.wall.agent())?).await, "JG313", "a path to the first agent, which may not hold")?;
        // An agent declared to hold has no start (`an-agent-start-takes-no-value-sides`, a must-not-compile program).
        Ok(())
    })
}

/// A unit is started under a kind the wall holds: the kind of a row the wall moved to is applied, and a kind nobody declared is
/// refused with JG1253, as is a kind the project declared that the wall never moved to.
#[test]
fn enforced_a_start_under_a_kind_the_wall_does_not_hold_is_refused_jg1253() -> Result<(), String> {
    run(async {
        let app = App::open().await?;
        let first = app.kinds.first().ok_or_else(|| String::from("no kind"))?;
        let _own = app.start(first, 0).await?;
        // A start under a kind nobody declared has no maker (`a-start-takes-no-kind-named-by-text`, a must-not-compile program).
        let body = Entity::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
        let unmoved = Shelf::<Entity>::of(app.project.id()).declared("a kind the wall never moved to", body).map_err(shown)?.1;
        let facts = standing(&[])?;
        let _act = app.project.carry(&Carried::declared(app.project.id(), &unmoved, &facts).map_err(shown)?, "declares a kind the wall never moves to").await?;
        let held_out = Starting::of_version(&unmoved).map_err(shown)?.stating(active()?);
        refused(app.wall.writer().apply(app.wall.command("a start under a kind the wall never moved to")?.starting(held_out)).await, "JG1253", "a start under a kind the wall never moved to")
    })
}
