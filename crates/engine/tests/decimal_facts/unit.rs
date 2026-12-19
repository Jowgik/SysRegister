//! A decimal fact on a stored unit (docs/research/decimal-facts.md, "Not covered"): a unit of a kind that holds a decimal attribute
//! is started through the writer with the fact stated at its declared scale, changed, and read back from its stored rows exact, its
//! units and its scale both. Each check is named by its bar of design/core-rules.md (thirteen of them: mutant and privacy are out by
//! the founder's word of 2026-11-19, "keep mutation nd privacy. run the 13"); compatibility is N/A before a first release. No
//! assert macro (clippy.toml): each returns `Result<(), String>`. The database is the one `DATABASE_URL` names.

use unit::records::Stateful;
use fixture::ProjectWall;
use crate::common::{DecimalWorld, Image, Founded, Lane, World, applied, image, lane_of, ok, recorded, denied, rows, run, sealer_of, shown, triggers};
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use engine::bind::Param;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use base::id as attribute;
use record::fact::{FactRow, Stance};
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::Instant;
use store::stored::Cell;
use tokio::sync::Barrier;
use transaction::outcome::Outcome as Recorded;
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Shelf, Version};
pub(crate) use fixture::shared::{outcome_name};
pub(crate) use fixture::carry::carry;
use fixture::lane::Writers;

/// The name of the kind whose units hold the decimal fact.
const KIND: &str = "rate";
/// The scale the rate is declared at: eight digits after the point, Yardik's `numeric(18,8)`.
const SCALE: i64 = 8;
/// The most whole units the rate takes: 1,000,000.00000000.
const MOST: i64 = 100_000_000_000_000;
/// One unit above the most.
const ABOVE: i64 = 100_000_000_000_001;
/// 1,450.12345678 at scale 8.
const GOOD: i64 = 145_012_345_678;
/// 1,451.00000000 at scale 8.
const NEXT: i64 = 145_100_000_000;

/// The attributes: the kind's state, the decimal it holds, and a decimal the wall declares and the kind does not hold.
#[derive(Debug, Clone)]
struct Names {
    state: Uuid,
    rate: Uuid,
    loose: Uuid,
}

impl Names {
    fn new() -> Self {
        Self { state: attribute::issue(), rate: attribute::issue(), loose: attribute::issue() }
    }
}

/// The rate kind: an entity, open or closed, holding one decimal fact.
fn kind(names: &Names) -> Result<Entity, String> {
    Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "closed"))
        .and_then(|entity| entity.with(names.rate, Sensitivity::NotSensitive))
        .map_err(shown)
}

/// Version 1 of the rate kind under the name `name`: a version holds no wall, so the one named `KIND` equals the project's.
fn version(names: &Names, name: &str) -> Result<Version<Entity>, String> {
    Ok(Shelf::<Entity>::of(Uuid::nil()).declared(name, kind(names)?).map_err(shown)?.1)
}

/// The declarations of the state, the rate at scale 8 and a loose decimal, as the project and each wall declare them.
fn declarations(names: &Names) -> Result<Vec<FactDeclaration>, String> {
    [(names.state, StatedLimits::text(0, 1_048_576, engine::declaration::format::every())), (names.rate, StatedLimits::decimal(SCALE, 0, MOST)), (names.loose, StatedLimits::decimal(SCALE, 0, MOST))]
        .iter()
        .map(|(attribute, limits)| FactDeclaration::parse(&attribute.to_string(), limits).map_err(shown))
        .collect()
}

/// A command of `world` that declares `declarations` and nothing else.
fn declaring(world: &World, declarations: &[FactDeclaration], reason: &str) -> Result<DeclaringCommand, String> {
    let mut sent = DeclaringCommand::new(world.received()?, String::from(reason)).map_err(shown)?;
    for declaration in declarations {
        sent = sent.declaring(Declare::Fact(declaration.clone()));
    }
    Ok(sent)
}

fn decimal(units: i64, scale: i64) -> Result<FactValue, String> {
    FactValue::decimal(units, scale).map_err(shown)
}

fn asked(attribute: Uuid, value: FactValue) -> FactAsk {
    FactAsk::new(attribute, value, Stance::Assert)
}

/// A start of a rate, open, stating `value` as its rate.
fn start_with(names: &Names, value: FactValue) -> Result<Starting, String> {
    let open = FactValue::text("open").map_err(shown)?;
    Ok(Starting::of_version(&version(names, KIND)?).map_err(shown)?.stating(asked(names.state, open)).stating(asked(names.rate, value)))
}

fn start(names: &Names, units: i64, scale: i64) -> Result<Starting, String> {
    start_with(names, decimal(units, scale)?)
}

fn change(unit: Uuid, attribute: Uuid, value: FactValue) -> Changing {
    Changing::new(unit).stating(asked(attribute, value))
}

/// A project that declares the rate kind and `count` walls that each declare the state, the rate at scale 8 and a loose decimal,
/// and carry the kind. The commands that built each wall and what came of them are kept, so a replay builds it the same.
struct Fix {
    lane: Lane,
    names: Names,
    walls: Vec<Founded>,
    setup: Vec<Vec<Command>>,
    setup_outcomes: Vec<Vec<Outcome>>,
}

/// A wall of `world` under the project `defines`, founded by `Lane::found_under` (design.md 4.7, 8: a project is a product wall, and
/// every consumer under it holds the project's version), with the founding as `Founded` holds it.
pub(crate) async fn kept_under(lane: &Lane, defines: &ProjectWall, mut world: World) -> Result<Founded, String> {
    let writer = lane.found_under(defines, &mut world, Clock::System).await?;
    let agent = world.first_agent.clone().ok_or_else(|| String::from("the founded wall has no first agent"))?;
    let (founding, outcome) = (world.founding()?, world.founded()?);
    Ok(Founded { world, writer, agent, founding, outcome, project: None, defines: None })
}

async fn fixture_on(lane: Lane, count: usize) -> Result<Fix, String> {
    let names = Names::new();
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let rate = version(&names, KIND)?;
    let covers = declarations(&names)?;
    ok(pwriter.apply(declaring(&project, &covers, "declares the facts the rate kind names")?).await, "the project declares the rate's facts")?;
    let declared = applied(pwriter.apply(carry(&project, &defines.defines(&rate, &covers).map_err(shown)?)?).await, "the project declares the rate kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, declared, &sealer_of(pwriter.wall())).await?;
    let (mut walls, mut setup, mut setup_outcomes) = (Vec::new(), Vec::new(), Vec::new());
    for _each in 0..count {
        let kept = kept_under(&lane, &defines, World::new()).await?;
        let commands: Vec<Command> = vec![declaring(&kept.world, &covers, "declares the rate's facts")?.into(), carry(&kept.world, &defines.moved(&rate, sealed.clone(), &covers).map_err(shown)?)?];
        let mut outcomes = Vec::new();
        for sent in &commands {
            outcomes.push(Outcome::Applied(applied(kept.writer.apply(sent.clone()).await, "the wall is built")?));
        }
        walls.push(kept);
        setup.push(commands);
        setup_outcomes.push(outcomes);
    }
    Ok(Fix { lane, names, walls, setup, setup_outcomes })
}

async fn fixture(count: usize) -> Result<Fix, String> {
    fixture_on(lane_of(16).await?, count).await
}

impl Fix {
    fn kept(&self, wall: usize) -> Result<&Founded, String> {
        self.walls.get(wall).ok_or_else(|| format!("no wall {wall}"))
    }

    fn starts(&self, wall: usize, starting: &Starting) -> Result<Command, String> {
        Ok(command(&self.kept(wall)?.world, "starts a rate")?.starting(starting.clone()))
    }

    fn changes(&self, wall: usize, changing: Changing) -> Result<Command, String> {
        Ok(command(&self.kept(wall)?.world, "changes a rate")?.changing(changing))
    }

    /// Start a good rate on `wall` and give its id.
    async fn started(&self, wall: usize) -> Result<Uuid, String> {
        let good = start(&self.names, GOOD, SCALE)?;
        ok(self.send(wall, self.starts(wall, &good)?).await?, "a start of a rate at 1450.12345678")?;
        Ok(good.unit())
    }

    async fn units(&self, wall: usize) -> Result<Vec<Start<Read>>, String> {
        rows(&self.lane.walls, self.writer(wall)?, store::record::start::StartColumn::Table).await
    }

    async fn facts(&self, wall: usize) -> Result<Vec<FactRow<Read>>, String> {
        rows(&self.lane.walls, self.writer(wall)?, store::record::fact::FactColumn::Table).await
    }

    /// The stored fact rows of `unit`, in the order its versions were made and, within one version, by line.
    async fn history(&self, wall: usize, unit: Uuid) -> Result<Vec<FactRow<Read>>, String> {
        let versions: Vec<record::state::VersionRow<Read>> = rows(&self.lane.walls, self.writer(wall)?, store::record::state::VersionColumn::Table).await?;
        let version_of: std::collections::BTreeMap<Uuid, i64> = versions.iter().filter(|row| row.unit() == unit).map(|row| (row.tx(), row.version())).collect();
        let mut ordered = Vec::new();
        for row in self.facts(wall).await?.into_iter().filter(|row| row.unit() == unit) {
            let version = version_of.get(&row.tx()).copied().ok_or_else(|| format!("a fact row of {unit} in transaction {} holds no version", row.tx()))?;
            ordered.push((version, row.line(), row));
        }
        ordered.sort_by_key(|(version, line, _row)| (*version, *line));
        Ok(ordered.into_iter().map(|(_version, _line, row)| row).collect())
    }

    /// The stored rows of the rate of `unit`, in the order its versions were made.
    async fn rates(&self, wall: usize, unit: Uuid) -> Result<Vec<FactRow<Read>>, String> {
        Ok(self.history(wall, unit).await?.into_iter().filter(|row| row.attribute() == self.names.rate).collect())
    }

    async fn image(&self, wall: usize) -> Result<Image, String> {
        image(&self.lane.walls, self.writer(wall)?).await
    }
}

/// The stored value is the decimal stated, exact: its units, its scale, its 16 stored bytes.
fn exact(row: &FactRow<Read>, units: i64, scale: i64) -> Result<(), String> {
    let stated = decimal(units, scale)?;
    match row.value() {
        FactValue::Decimal { 0: held, .. } if held.units() == units && held.scale().digits() == scale && row.value().encode() == stated.encode() && row.value().encode().len() == 16 => Ok(()),
        other @ (FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::YesNo { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Number { .. } | FactValue::Decimal { .. }) => Err(format!("the stored rate is {other:?}, want {units} units at scale {scale}")),
    }
}

fn fact_cause(refusal: FactRefusal) -> Cause {
    Cause::Fact(refusal)
}

// ---- correct (bar 5) ----

#[test]
fn correct_a_decimal_fact_stated_on_a_unit_is_stored_and_read_back_exact_and_each_wrong_one_is_refused_with_its_code() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let unit = fix.started(0).await?;
        let first = fix.rates(0, unit).await?;
        let [stored] = <[FactRow<Read>; 1]>::try_from(first).map_err(|held| format!("{} rate rows after a start, want 1", held.len()))?;
        exact(&stored, GOOD, SCALE)?;
        println!("correct: decimal: stated 1450.12345678 at scale 8, read back {:?}", stored.value());
        for (units, scale, cause, what) in [
            (14_501_234, 4, fact_cause(FactRefusal::FactScaleWrong), "1450.1234 at scale 4 where scale 8 is declared"),
            (ABOVE, SCALE, fact_cause(FactRefusal::FactAboveRange), "one unit above the most"),
            (-1, SCALE, fact_cause(FactRefusal::FactBelowRange), "one unit below the least"),
        ] {
            denied(fix.send(0, fix.starts(0, &start(names, units, scale)?)?).await?, cause, what)?;
        }
        let number = start_with(names, FactValue::number(GOOD))?;
        denied(fix.send(0, fix.starts(0, &number)?).await?, Cause::Declaration(DeclarationRefusal::ValueTypeMismatch), "a number where a decimal is declared")?;
        for edge in [0, MOST] {
            let held = start(names, edge, SCALE)?;
            ok(fix.send(0, fix.starts(0, &held)?).await?, &format!("the edge {edge}"))?;
            let back = fix.rates(0, held.unit()).await?;
            exact(back.first().ok_or_else(|| format!("no rate row of the edge {edge}"))?, edge, SCALE)?;
        }
        ok(fix.send(0, fix.changes(0, change(unit, names.rate, decimal(NEXT, SCALE)?))?).await?, "the rate changed to 1451.00000000")?;
        denied(fix.send(0, fix.changes(0, change(unit, names.rate, decimal(14_510, 1)?))?).await?, fact_cause(FactRefusal::FactScaleWrong), "1451.0 at scale 1")?;
        let history = fix.rates(0, unit).await?;
        match history.as_slice() {
            [was, now] => {
                exact(was, GOOD, SCALE)?;
                exact(now, NEXT, SCALE)
            }
            other => Err(format!("{} rate rows after a start and one change, want 2", other.len())),
        }
    })
}

// ---- immutable (bar 1) ----

#[test]
fn immutable_a_stored_decimal_fact_changed_around_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let unit = fix.started(0).await?;
        ok(fix.send(0, fix.changes(0, change(unit, names.rate, decimal(NEXT, SCALE)?))?).await?, "a change")?;
        let before = (fix.units(0).await?.len(), fix.facts(0).await?.len());
        denied(fix.send(0, fix.starts(0, &start(names, 14_501_234, 4)?)?).await?, fact_cause(FactRefusal::FactScaleWrong), "a start at the wrong scale")?;
        let after = (fix.units(0).await?.len(), fix.facts(0).await?.len());
        if before != after {
            return Err(format!("a refused start wrote rows: units and facts {before:?} before, {after:?} after"));
        }
        let history = fix.rates(0, unit).await?;
        let first = history.first().ok_or_else(|| String::from("no rate row"))?;
        exact(first, GOOD, SCALE)?;
        println!("immutable: decimal: the unit holds {} rate rows after a start and one change; the first still reads 1450.12345678", history.len());
        let clean = fix.lane.walls.verify(fix.writer(0)?, &Publication::Nothing).await.map_err(shown)?;
        if !clean.findings().is_empty() {
            return Err(format!("a clean wall gave {:?}", clean.findings()));
        }
        let pool = PgPoolOptions::new().max_connections(2).connect(&fix.lane.url).await.map_err(shown)?;
        let forged = decimal(1, SCALE)?.encode();
        let mut update = Query::update();
        let statement = update
            .table(store::record::fact::FactColumn::Table)
            .value(store::record::fact::FactColumn::Value, Expr::val(Cell::Bytes(forged).value()))
            .and_where(Expr::col(store::record::fact::FactColumn::Unit).eq(Expr::val(Cell::Id(unit).value())))
            .and_where(Expr::col(store::record::fact::FactColumn::Attribute).eq(Expr::val(Cell::Id(names.rate).value())));
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&pool).await.map_err(shown)?;
        pool.close().await;
        let report = fix.lane.walls.verify(fix.writer(0)?, &Publication::Nothing).await.map_err(shown)?;
        println!("immutable: decimal: forged {} rate rows to 0.00000001 around the engine: findings {}", done.rows_affected(), report.findings().len());
        if done.rows_affected() == 2 && !report.findings().is_empty() { Ok(()) } else { Err(format!("rows touched {}, findings {:?}", done.rows_affected(), report.findings())) }
    })
}

// ---- deterministic (bar 2) ----

#[test]
fn deterministic_a_replay_of_acts_stating_decimal_facts_gives_the_same_outcomes_and_rows_and_the_reversed_order_differs() -> Result<(), String> {
    run(async {
        let fix = fixture(3).await?;
        let names = &fix.names;
        let good = start(names, GOOD, SCALE)?;
        let unit = good.unit();
        let list = vec![
            fix.starts(0, &good)?,
            fix.starts(0, &start(names, 14_501_234, 4)?)?,
            fix.changes(0, change(unit, names.rate, decimal(NEXT, SCALE)?))?,
            fix.changes(0, change(unit, names.rate, decimal(ABOVE, SCALE)?))?,
        ];
        let kept = fix.kept(0)?;
        let mut outcomes = vec![kept.outcome.clone()];
        outcomes.extend(fix.setup_outcomes.first().ok_or_else(|| String::from("no setup outcomes"))?.iter().cloned());
        for sent in &list {
            outcomes.push(fix.send(0, sent.clone()).await?.map_err(shown)?);
        }
        let names_of: Vec<&str> = outcomes.iter().map(outcome_name).collect();
        println!("deterministic: decimal: the first run's outcomes {names_of:?}");
        let first = fix.image(0).await?;
        let by = recorded(&fix.lane.walls, fix.writer(0)?).await?;
        let second = fix.lane.sharing().await?;
        let again = second.refound(&kept.world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut replayed = vec![kept.outcome.clone()];
        for sent in fix.setup.first().ok_or_else(|| String::from("no setup"))?.iter().chain(&list) {
            replayed.push(again.apply(sent.clone()).await.map_err(|failure| format!("the replay of an act: {failure:?}"))?);
        }
        if outcomes != replayed {
            return Err(String::from("the replay answered some act differently"));
        }
        if first != image(&second.walls, &again).await? {
            return Err(String::from("the replay holds other rows than the first run"));
        }
        let (forward, mirror) = (start(names, GOOD, SCALE)?, start(names, GOOD, SCALE)?);
        let mut forward_names = Vec::new();
        for sent in [fix.starts(1, &forward)?, fix.changes(1, change(forward.unit(), names.rate, decimal(NEXT, SCALE)?))?] {
            forward_names.push(outcome_name(&fix.send(1, sent).await?.map_err(shown)?));
        }
        let mut backward_names = Vec::new();
        for sent in [fix.changes(2, change(mirror.unit(), names.rate, decimal(NEXT, SCALE)?))?, fix.starts(2, &mirror)?] {
            backward_names.push(outcome_name(&fix.send(2, sent).await?.map_err(shown)?));
        }
        let (ahead, behind) = (fix.rates(1, forward.unit()).await?, fix.rates(2, mirror.unit()).await?);
        println!("deterministic: decimal: forward {forward_names:?} leaves {} rate rows, reversed {backward_names:?} leaves {}", ahead.len(), behind.len());
        let last_ahead = ahead.last().ok_or_else(|| String::from("no rate row forward"))?;
        let last_behind = behind.last().ok_or_else(|| String::from("no rate row reversed"))?;
        exact(last_ahead, NEXT, SCALE)?;
        exact(last_behind, GOOD, SCALE)?;
        if forward_names == ["applied", "applied"] && backward_names == ["refused", "applied"] { Ok(()) } else { Err(String::from("the reversed order did not differ from the forward order")) }
    })
}

// ---- ssot (bar 3) ----

#[test]
fn ssot_the_decimal_a_unit_holds_now_is_the_one_its_stored_history_rebuilds() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let unit = fix.started(0).await?;
        ok(fix.send(0, fix.changes(0, change(unit, names.rate, decimal(NEXT, SCALE)?))?).await?, "a change")?;
        let history = fix.history(0, unit).await?;
        let mut rebuilt: Vec<(Uuid, FactValue)> = Vec::new();
        for row in &history {
            rebuilt.retain(|(attribute, _value)| *attribute != row.attribute());
            if matches!(row.stance(), record::fact::Stance::Assert) {
                rebuilt.push((row.attribute(), row.value().clone()));
            }
        }
        rebuilt.sort_by_key(|(attribute, _value)| *attribute);
        let current = fix.lane.walls.current_facts(fix.writer(0)?, unit).await.map_err(shown)?;
        let units: std::collections::BTreeSet<Uuid> = current.iter().map(FactRow::unit).collect();
        if units.len() != 1 || !units.contains(&unit) {
            return Err(format!("{} units shown, want 1", units.len()));
        }
        let mut held: Vec<(Uuid, FactValue)> = current.iter().filter(|row| matches!(row.stance(), record::fact::Stance::Assert)).map(|row| (row.attribute(), row.value().clone())).collect();
        held.sort_by_key(|(attribute, _value)| *attribute);
        let rate = held.iter().find(|(attribute, _value)| *attribute == names.rate).map(|(_attribute, value)| value.clone());
        println!("ssot: decimal: the writer holds the rate {rate:?}; the history of {} rows rebuilds {} facts", history.len(), rebuilt.len());
        if held != rebuilt {
            return Err(format!("the writer holds {held:?}, the history rebuilds {rebuilt:?}"));
        }
        if rate == Some(decimal(NEXT, SCALE)?) { Ok(()) } else { Err(format!("the rate held now is {rate:?}, want 1451.00000000")) }
    })
}

// ---- connected (bar 4) ----

#[test]
fn connected_a_decimal_fact_is_held_only_by_a_unit_of_a_kind_that_holds_its_attribute() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let unit = fix.started(0).await?;
        let units = fix.units(0).await?;
        let held = units.iter().find(|row| row.unit() == unit).map(|row| (row.under().name().to_owned(), row.under().version()));
        if held != Some((KIND.to_owned(), 1)) {
            return Err(format!("the unit holds {held:?}, want (rate, 1)"));
        }
        denied(
            fix.send(0, fix.changes(0, change(attribute::issue(), names.rate, decimal(NEXT, SCALE)?))?).await?,
            Cause::of_record(RecordRefusal::UnitUnknown),
            "a rate of a unit that was never started",
        )?;
        let stranger = Starting::of_version(&version(names, "no such kind")?).map_err(shown)?.stating(asked(names.rate, decimal(GOOD, SCALE)?));
        denied(fix.send(0, fix.starts(0, &stranger)?).await?, Cause::Kind(Rule::UnitOfNoKindInForce), "a decimal on a unit of a kind the wall does not hold")?;
        let loose = start(names, GOOD, SCALE)?.stating(asked(names.loose, decimal(GOOD, SCALE)?));
        denied(fix.send(0, fix.starts(0, &loose)?).await?, Cause::Kind(Rule::Unit(KindRefusal::AttributeNotInKind)), "a declared decimal the kind does not hold")?;
        let now = fix.units(0).await?.len();
        println!("connected: decimal: the unit holds {held:?}; three refused asks, unit rows {} before and {now} after", units.len());
        if now == units.len() { Ok(()) } else { Err(format!("a refused start wrote {} unit rows", now.saturating_sub(units.len()))) }
    })
}

// ---- enforced (bar 6) ----

#[test]
fn enforced_a_decimal_fact_enters_only_through_the_one_door_and_another_walls_origin_reaches_none() -> Result<(), String> {
    run(async {
        let fix = fixture(2).await?;
        let names = &fix.names;
        let before = (fix.units(0).await?.len(), fix.facts(0).await?.len());
        denied(fix.send(0, fix.starts(0, &start(names, 14_501_234, 4)?)?).await?, fact_cause(FactRefusal::FactScaleWrong), "the wrong scale, at the one door")?;
        match fix.send(0, fix.starts(1, &start(names, GOOD, SCALE)?)?).await? {
            Ok(Outcome::Unproven(_)) | Err(_) => {}
            other => return Err(format!("a decimal fact signed by another wall's origin: want Unproven or an error, got {other:?}")),
        }
        let after = (fix.units(0).await?.len(), fix.facts(0).await?.len());
        println!("enforced: decimal: two entries kept out, units and facts {before:?} before and {after:?} after");
        if before == after { Ok(()) } else { Err(format!("a refused act wrote rows: {before:?} before, {after:?} after")) }
    })
}

// ---- atomic (bar 7) ----

#[test]
fn atomic_a_good_decimal_beside_a_wrong_one_in_one_act_leaves_neither() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let (good, bad) = (start(names, GOOD, SCALE)?, start(names, 14_501_234, 4)?);
        let both = command(&fix.kept(0)?.world, "two starts")?.starting(good.clone()).starting(bad);
        let before = (fix.units(0).await?.len(), fix.facts(0).await?.len());
        denied(fix.send(0, both).await?, fact_cause(FactRefusal::FactScaleWrong), "a good start and a wrong scale in one act")?;
        if (fix.units(0).await?.len(), fix.facts(0).await?.len()) != before {
            return Err(String::from("a refused act left a row of its good start"));
        }
        ok(fix.send(0, fix.starts(0, &good)?).await?, "the good start alone, whose id the refused act held")?;
        let (first, second) = (fix.started(0).await?, fix.started(0).await?);
        let facts = fix.facts(0).await?.len();
        let two = command(&fix.kept(0)?.world, "two changes")?
            .changing(change(first, names.rate, decimal(NEXT, SCALE)?))
            .changing(change(second, names.rate, decimal(ABOVE, SCALE)?));
        denied(fix.send(0, two).await?, fact_cause(FactRefusal::FactAboveRange), "a good change and one above the most in one act")?;
        if fix.facts(0).await?.len() != facts {
            return Err(String::from("a refused act left a fact row of its good change"));
        }
        exact(fix.rates(0, first).await?.last().ok_or_else(|| String::from("no rate row"))?, GOOD, SCALE)?;
        ok(fix.send(0, fix.changes(0, change(first, names.rate, decimal(NEXT, SCALE)?))?).await?, "the good change alone")
    })
}

// ---- isolated (bar 8) ----

#[test]
fn isolated_decimal_facts_stated_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), String> {
    run(async {
        let fix = fixture(2).await?;
        let names = &fix.names;
        let theirs = start(names, GOOD, SCALE)?;
        ok(fix.send(1, fix.starts(1, &theirs)?).await?, "wall B starts a rate")?;
        let before = fix.image(1).await?;
        let mine = fix.started(0).await?;
        denied(fix.send(0, fix.starts(0, &start(names, 14_501_234, 4)?)?).await?, fact_cause(FactRefusal::FactScaleWrong), "wall A refuses the wrong scale")?;
        ok(fix.send(0, fix.changes(0, change(mine, names.rate, decimal(NEXT, SCALE)?))?).await?, "wall A changes its rate")?;
        denied(
            fix.send(0, fix.changes(0, change(theirs.unit(), names.rate, decimal(NEXT, SCALE)?))?).await?,
            Cause::of_record(RecordRefusal::UnitUnknown),
            "wall A changes the rate of wall B",
        )?;
        exact(fix.rates(1, theirs.unit()).await?.last().ok_or_else(|| String::from("no rate row in wall B"))?, GOOD, SCALE)?;
        if before == fix.image(1).await? { Ok(()) } else { Err(String::from("acts of wall A changed wall B's record")) }
    })
}

// ---- concurrent (bar 9) ----

#[test]
fn concurrent_a_good_and_a_wrong_decimal_change_race_on_one_unit_in_twenty_rounds_and_each_gets_its_one_outcome() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        for round in 1..=20_usize {
            let unit = fix.started(0).await?;
            let barrier = Arc::new(Barrier::new(2));
            let mut tasks = Vec::new();
            for sent in [fix.changes(0, change(unit, names.rate, decimal(NEXT, SCALE)?))?, fix.changes(0, change(unit, names.rate, decimal(14_510, 1)?))?] {
                let (writer, barrier) = (fix.writer(0)?.clone(), Arc::clone(&barrier));
                tasks.push(tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    writer.apply(sent).await
                }));
            }
            let mut results = Vec::new();
            for task in tasks {
                results.push(task.await.map_err(shown)?);
            }
            let [good, bad] = <[_; 2]>::try_from(results).map_err(|left| format!("{left:?}"))?;
            ok(good, &format!("round {round}: the good change"))?;
            denied(bad, fact_cause(FactRefusal::FactScaleWrong), &format!("round {round}: the wrong scale"))?;
            exact(fix.rates(0, unit).await?.last().ok_or_else(|| String::from("no rate row"))?, NEXT, SCALE)?;
        }
        println!("concurrent: decimal: 20 rounds of a good and a wrong-scale change racing on one unit, one outcome each, no deadlock");
        Ok(())
    })
}

// ---- audited (bar 10) ----

#[test]
fn audited_every_decimal_fact_applied_or_refused_shows_its_agent_its_outcome_with_its_code_and_its_reason() -> Result<(), String> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let writer = fix.writer(0)?;
        let good = start(names, GOOD, SCALE)?;
        let mut acts: Vec<(Uuid, Recorded<Cause>, &str)> = Vec::new();
        acts.push((applied(fix.send(0, fix.starts(0, &good)?).await?, "the good start")?.transaction(), Recorded::Applied, "applied start"));
        let scale = fact_cause(FactRefusal::FactScaleWrong);
        let above = fact_cause(FactRefusal::FactAboveRange);
        let first = crate::common::refused(fix.send(0, fix.starts(0, &start(names, 14_501_234, 4)?)?).await?, scale.clone(), "the wrong scale")?;
        acts.push((first.transaction(), Recorded::Refused(scale), "refused start"));
        let second = crate::common::refused(fix.send(0, fix.changes(0, change(good.unit(), names.rate, decimal(ABOVE, SCALE)?))?).await?, above.clone(), "above the most")?;
        acts.push((second.transaction(), Recorded::Refused(above), "refused change"));
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&fix.lane.walls, writer, store::transaction::Column::Table).await?;
        let held = triggers(&fix.lane.walls, writer).await?;
        for (id, outcome, what) in acts {
            let header = headers.iter().find(|header| header.id() == id).ok_or_else(|| format!("{what}: no transaction row"))?;
            let named = held.iter().find(|each| each.id() == header.trigger()).ok_or_else(|| format!("{what}: no trigger row"))?;
            println!("audited: decimal: {what}: outcome {:?}, reason {:?}, agent {}", header.outcome(), header.reason(), named.agent());
            if header.outcome() != outcome {
                return Err(format!("{what}: the record holds {:?}, want {outcome:?}", header.outcome()));
            }
            if named.agent() != fix.kept(0)?.world.agent || header.reason().is_empty() {
                return Err(format!("{what}: the agent is {} or the reason is empty", named.agent()));
            }
        }
        Ok(())
    })
}

// ---- compatibility (bar 12) ----

#[test]
fn compatibility_is_not_applicable_before_a_first_release() -> Result<(), String> {
    let version = env!("CARGO_PKG_VERSION");
    if version.starts_with("0.") { Ok(()) } else { Err(format!("compatibility is required once the engine has a first release: version {version}")) }
}

// ---- load (bar 14) ----

/// What runs here: 10,000 starts of a rate, each stating a decimal, in acts of 100 by 8 callers, each read back exact, and 500
/// refused starts at the wrong scale one act each, each timed. The cell's limits (10 companies, 200,000 units) are not run.
#[test]
fn load_ten_thousand_units_each_stating_a_decimal_fact_are_written_and_read_back_exact() -> Result<(), String> {
    const PER_ACT: usize = 100;
    const CALLERS: usize = 8;
    const UNITS: usize = 10_000;
    const REFUSED: usize = 500;
    run(async {
        let fix = Arc::new(fixture_on(lane_of(8).await?, 1).await?);
        let acts = UNITS.div_ceil(PER_ACT);
        let made = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..CALLERS {
            let fix = Arc::clone(&fix);
            callers.push(tokio::spawn(async move {
                let mut units = Vec::new();
                for act in (caller..acts).step_by(CALLERS) {
                    let mut sent = command(&fix.kept(0)?.world, "starts rates")?;
                    for line in 0..PER_ACT {
                        let units_of = i64::try_from(act.saturating_mul(PER_ACT).saturating_add(line)).map_err(shown)?;
                        let each = start(&fix.names, units_of, SCALE)?;
                        units.push((each.unit(), units_of));
                        sent = sent.starting(each);
                    }
                    ok(fix.send(0, sent).await?, "an act of 100 starts")?;
                }
                Ok::<Vec<(Uuid, i64)>, String>(units)
            }));
        }
        let mut started = Vec::new();
        for caller in callers {
            started.extend(caller.await.map_err(shown)??);
        }
        let wrote = made.elapsed().as_secs_f64();
        let refusing = Instant::now();
        for _each in 0..REFUSED {
            denied(fix.send(0, fix.starts(0, &start(&fix.names, GOOD, 4)?)?).await?, fact_cause(FactRefusal::FactScaleWrong), "a wrong scale")?;
        }
        let refusals = refusing.elapsed().as_secs_f64();
        let reading = Instant::now();
        let stored = fix.facts(0).await?;
        let read = reading.elapsed().as_secs_f64();
        let by_unit: std::collections::BTreeMap<Uuid, &FactRow<Read>> = stored.iter().filter(|row| row.attribute() == fix.names.rate).map(|row| (row.unit(), row)).collect();
        let mut wrong = 0_usize;
        for (unit, units) in &started {
            if by_unit.get(unit).is_none_or(|row| exact(row, *units, SCALE).is_err()) {
                wrong = wrong.saturating_add(1);
            }
        }
        println!(
            "load: decimal: {} units each stating a decimal in {wrote:.3} s ({:.0} a second, {CALLERS} callers, {PER_ACT} a act); {REFUSED} wrong scales refused in {refusals:.3} s; {} fact rows read back in {read:.3} s, {wrong} not exact",
            started.len(),
            f64::from(u32::try_from(started.len()).map_err(shown)?) / wrote,
            stored.len()
        );
        if started.len() == UNITS && wrong == 0 { Ok(()) } else { Err(format!("{} units started, {wrong} not read back exact", started.len())) }
    })
}

pub(crate) fn command(world: &World, reason: &str) -> Result<Command, String> {
    Command::new(world.received()?, String::from(reason), Vec::new()).map_err(shown)
}


impl Writers for Fix {
    fn writer(&self, wall: usize) -> Result<&Writer, String> {
        Ok(&self.kept(wall)?.writer)
    }
}
