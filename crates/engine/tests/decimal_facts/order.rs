//! The decimal order through the writer: a kind "banded" holds a rate (scale 8) and a ceiling (scale 4) and declares three rules
//! over them, each judged by the operators' order of a decimal (`Decimal::compare`, exact at any two scales): the rate above 0
//! (a constant at scale 0), the rate at most the ceiling, and the ceiling between 1 (scale 0) and 100000.0 (scale 1). Each check is
//! named by its bar of design/core-rules.md (thirteen of them: mutant and privacy are out by the founder's word of 2026-11-19,
//! "keep mutation nd privacy. run the 13"); bar 11 is `proof.rs`'s order check, bar 12 is N/A before a first release. No assert
//! macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one `DATABASE_URL` names.

use unit::records::Stateful;
use crate::common::{DecimalWorld, Failure, Image, Founded, Lane, World, applied, image, lane_of, ok, recorded, refused, denied, rows, run, sealer_of, triggers};
use base::decimal::Decimal;
use base::fact::{FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::bind::Param;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Operand, Operator, Rule as Guard};
use operators::value::Value;
use base::id as attribute;
use record::fact::{FactRow, Stance};
use record::refusal::Refusal as RecordRefusal;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use sqlx::postgres::PgPoolOptions;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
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
use fixture::shared::fact_of;

/// The kind's name.
const KIND: &str = "banded";
/// The rate's scale.
const RATE: i64 = 8;
/// The ceiling's scale.
const CEILING: i64 = 4;
/// 1450.12345678.
const GOOD_RATE: i64 = 145_012_345_678;
/// 1500.0000.
const GOOD_CEILING: i64 = 15_000_000;
/// 1500.00000000: equal to the ceiling 1500.0000 at another scale.
const AT_CEILING: i64 = 150_000_000_000;
/// 1500.00000001: one unit of scale 8 above the ceiling 1500.0000.
const ABOVE_CEILING: i64 = 150_000_000_001;
/// 1600.00000000.
const RAISED_RATE: i64 = 160_000_000_000;
/// 2000.0000.
const RAISED_CEILING: i64 = 20_000_000;
/// 1.0000: the band's low end at scale 4.
const BAND_LOW: i64 = 10_000;
/// 100000.0000: the band's high end at scale 4.
const BAND_HIGH: i64 = 1_000_000_000;

/// The attributes: the state, the rate and the ceiling.
#[derive(Debug, Clone)]
struct Names {
    state: Uuid,
    rate: Uuid,
    ceiling: Uuid,
}

fn constant(units: i64, scale: i64) -> Result<Value, Failure> {
    Ok(FactValue::decimal(units, scale).map(Value::fact)?)
}

/// The kind: the rate above 0, the rate at most the ceiling, the ceiling between 1 and 100000.0, judged in that order.
fn kind(names: &Names) -> Result<Entity, Failure> {
    let positive = Guard::declared(fact_of(names.rate), Operator::GreaterThan, Operand::Constant(constant(0, 0)?))?;
    let within = Guard::declared(fact_of(names.rate), Operator::LessThanOrEqual, fact_of(names.ceiling))?;
    let banded = Guard::declared(fact_of(names.ceiling), Operator::Between, Operand::Bounds { low: constant(1, 0)?, high: constant(1_000_000, 1)? })?;
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(names.rate, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.ceiling, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(positive))
        .and_then(|entity| entity.ruled(within))
        .and_then(|entity| entity.ruled(banded))?)
}

/// Version 1 of the kind: what the project declares and every start names (a version holds no wall, so this one equals the project's).
fn version(names: &Names) -> Result<Version<Entity>, Failure> {
    Ok(Shelf::<Entity>::of(Uuid::nil()).declared(KIND, kind(names)?)?.1)
}

/// The declarations of the state, the rate at scale 8 and the ceiling under `ceiling`: the attributes the kind names.
fn declarations(names: &Names, ceiling: &StatedLimits) -> Result<Vec<FactDeclaration>, Failure> {
    [(names.state, StatedLimits::text(0, 1_048_576, engine::declaration::format::every())), (names.rate, StatedLimits::decimal(RATE, -100_000_000_000_000, 100_000_000_000_000)), (names.ceiling, ceiling.clone())]
        .iter()
        .map(|(attribute, limits)| -> Result<FactDeclaration, Failure> { Ok(FactDeclaration::parse(&attribute.to_string(), limits)?) })
        .collect()
}

/// A command of `world` that declares `declarations` and nothing else.
fn declaring(world: &World, declarations: &[FactDeclaration]) -> Result<DeclaringCommand, Failure> {
    let mut sent = DeclaringCommand::new(world.received()?, String::from("declares the facts"))?;
    for declaration in declarations {
        sent = sent.declaring(Declare::Fact(declaration.clone()));
    }
    Ok(sent)
}

fn decimal(units: i64, scale: i64) -> Result<FactValue, Failure> {
    Ok(FactValue::decimal(units, scale)?)
}

fn asked(attribute: Uuid, value: FactValue) -> FactAsk {
    FactAsk::new(attribute, value, Stance::Assert)
}

fn opened(names: &Names) -> Result<Starting, Failure> {
    let open = FactValue::text("open")?;
    Ok(Starting::of_version(&version(names)?)?.stating(asked(names.state, open)))
}

/// A start stating the rate (scale 8) and the ceiling (scale 4).
fn start(names: &Names, rate: i64, ceiling: i64) -> Result<Starting, Failure> {
    Ok(opened(names)?.stating(asked(names.rate, decimal(rate, RATE)?)).stating(asked(names.ceiling, decimal(ceiling, CEILING)?)))
}

fn rate_to(names: &Names, unit: Uuid, rate: i64) -> Result<Changing, Failure> {
    Ok(Changing::new(unit).stating(asked(names.rate, decimal(rate, RATE)?)))
}

fn ceiling_to(names: &Names, unit: Uuid, ceiling: i64) -> Result<Changing, Failure> {
    Ok(Changing::new(unit).stating(asked(names.ceiling, decimal(ceiling, CEILING)?)))
}

fn broken(refusal: OperatorRefusal) -> Cause {
    Cause::Kind(engine::kind_rules::refusal::Rule::Unit(KindRefusal::Operator(refusal)))
}

/// A project declaring the kind and walls carrying it, each with the commands that built it and what came of them, so a replay
/// builds a wall the same.
struct Fix {
    lane: Lane,
    names: Names,
    defines: fixture::ProjectWall,
    version: Version<Entity>,
    sealed: Declaring,
    walls: Vec<Founded>,
    setup: Vec<Vec<Command>>,
    setup_outcomes: Vec<Vec<Outcome>>,
}

async fn fixture_on(lane: Lane, count: usize) -> Result<Fix, Failure> {
    let names = Names { state: attribute::issue(), rate: attribute::issue(), ceiling: attribute::issue() };
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let version = version(&names)?;
    let covers = declarations(&names, &StatedLimits::decimal(CEILING, 0, 10_000_000_000))?;
    ok(pwriter.apply(declaring(&project, &covers)?).await, "the project declares the facts the kind names")?;
    let declared = applied(pwriter.apply(carry(&project, &defines.defines(&version, &covers)?)?).await, "the project declares the kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, declared, &sealer_of(pwriter.wall())).await?;
    let mut fix = Fix { lane, names, defines, version, sealed, walls: Vec::new(), setup: Vec::new(), setup_outcomes: Vec::new() };
    for _each in 0..count {
        let _wall = fix.wall(&StatedLimits::decimal(CEILING, 0, 10_000_000_000)).await?;
    }
    Ok(fix)
}

async fn fixture(count: usize) -> Result<Fix, Failure> {
    fixture_on(lane_of(16).await?, count).await
}

impl Fix {
    /// A wall that declares the state, the rate at scale 8 and the ceiling under `ceiling`, and carries the kind; its index.
    async fn wall(&mut self, ceiling: &StatedLimits) -> Result<usize, Failure> {
        let kept = crate::unit::kept_under(&self.lane, &self.defines, World::new()).await?;
        let covers = declarations(&self.names, ceiling)?;
        let commands: Vec<Command> = vec![declaring(&kept.world, &covers)?.into(), carry(&kept.world, &self.defines.moved(&self.version, self.sealed.clone(), &covers)?)?];
        let mut outcomes = Vec::new();
        for sent in &commands {
            outcomes.push(Outcome::Applied(applied(kept.writer.apply(sent.clone()).await, "the wall is built")?));
        }
        self.walls.push(kept);
        self.setup.push(commands);
        self.setup_outcomes.push(outcomes);
        self.walls.len().checked_sub(1).ok_or_else(|| Failure::missing("wall kept", "the scene"))
    }

    fn kept(&self, wall: usize) -> Result<&Founded, Failure> {
        self.walls.get(wall).ok_or_else(|| Failure::missing("wall of the scene at the place", &wall))
    }

    fn starts(&self, wall: usize, starting: &Starting) -> Result<Command, Failure> {
        Ok(command(&self.kept(wall)?.world, "starts a banded unit")?.starting(starting.clone()))
    }

    fn changes(&self, wall: usize, changing: Changing) -> Result<Command, Failure> {
        Ok(command(&self.kept(wall)?.world, "changes a banded unit")?.changing(changing))
    }

    /// Start a unit at the good rate and ceiling on `wall` and give its id.
    async fn started(&self, wall: usize) -> Result<Uuid, Failure> {
        let good = start(&self.names, GOOD_RATE, GOOD_CEILING)?;
        ok(self.send(wall, self.starts(wall, &good)?).await?, "a start at 1450.12345678 under 1500.0000")?;
        Ok(good.unit())
    }

    /// How many unit rows and fact rows the wall holds.
    async fn counts(&self, wall: usize) -> Result<(usize, usize), Failure> {
        let units: Vec<record::start::Start<Read>> = rows(&self.lane.walls, self.writer(wall)?, store::record::start::StartColumn::Table).await?;
        Ok((units.len(), self.facts(wall).await?.len()))
    }

    async fn facts(&self, wall: usize) -> Result<Vec<FactRow<Read>>, Failure> {
        rows(&self.lane.walls, self.writer(wall)?, store::record::fact::FactColumn::Table).await
    }

    /// The stored fact rows of `unit`, in the order its versions were made and, within one version, by line.
    async fn history(&self, wall: usize, unit: Uuid) -> Result<Vec<FactRow<Read>>, Failure> {
        let versions: Vec<record::state::VersionRow<Read>> = rows(&self.lane.walls, self.writer(wall)?, store::record::state::VersionColumn::Table).await?;
        let version_of: BTreeMap<Uuid, i64> = versions.iter().filter(|row| row.unit() == unit).map(|row| (row.tx(), row.version())).collect();
        let mut ordered = Vec::new();
        for row in self.facts(wall).await?.into_iter().filter(|row| row.unit() == unit) {
            let version = version_of.get(&row.tx()).copied().ok_or_else(|| Failure::missing("version of the unit a fact row of the transaction holds", &(unit, row.tx())))?;
            ordered.push((version, row.line(), row));
        }
        ordered.sort_by_key(|(version, line, _row)| (*version, *line));
        Ok(ordered.into_iter().map(|(_version, _line, row)| row).collect())
    }

    /// The last stored value of `attribute` of `unit`, as a decimal.
    async fn last(&self, wall: usize, unit: Uuid, attribute: Uuid) -> Result<Decimal, Failure> {
        let history = self.history(wall, unit).await?;
        let row = history.iter().rev().find(|row| row.attribute() == attribute).ok_or_else(|| Failure::missing("row of the attribute on the unit", &(attribute, unit)))?;
        held(row.value())
    }

    async fn image(&self, wall: usize) -> Result<Image, Failure> {
        image(&self.lane.walls, self.writer(wall)?).await
    }
}

fn held(value: &FactValue) -> Result<Decimal, Failure> {
    match value {
        FactValue::Decimal { 0: decimal, .. } => Ok(decimal.clone()),
        other @ (FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::YesNo { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Number { .. }) => Err(Failure::unequal("the stored value", "a decimal", other)),
    }
}

fn is(found: &Decimal, units: i64, scale: i64, what: &str) -> Result<(), Failure> {
    if found.units() == units && found.scale().digits() == scale { Ok(()) } else { Err(Failure::unequal("the units and the scale of the decimal held", &(units, scale), found).within(what)) }
}

// ---- correct (bar 5) ----

#[test]
fn correct_order_each_decimal_rule_holds_at_its_edge_across_two_scales_and_refuses_one_unit_past_it_with_its_code() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let cases = [
            (AT_CEILING, GOOD_CEILING, None, "1500.00000000 under 1500.0000: equal at two scales"),
            (ABOVE_CEILING, GOOD_CEILING, Some(OperatorRefusal::MustBeLessOrEqual), "1500.00000001 under 1500.0000"),
            (1, GOOD_CEILING, None, "0.00000001 above 0 at scale 0"),
            (0, GOOD_CEILING, Some(OperatorRefusal::MustBeGreater), "0.00000000 above 0 at scale 0"),
            (-1, GOOD_CEILING, Some(OperatorRefusal::MustBeGreater), "-0.00000001 above 0 at scale 0"),
            (100_000_000, BAND_LOW, None, "a ceiling of 1.0000 at the band's low end 1 at scale 0"),
            (1, 9_999, Some(OperatorRefusal::MustBeBetween), "a ceiling of 0.9999 below the band"),
            (100_000_000, BAND_HIGH, None, "a ceiling of 100000.0000 at the band's high end 100000.0 at scale 1"),
            (100_000_000, 1_000_000_001, Some(OperatorRefusal::MustBeBetween), "a ceiling of 100000.0001 above the band"),
        ];
        for (rate, ceiling, refusal, what) in cases {
            let got = fix.send(0, fix.starts(0, &start(names, rate, ceiling)?)?).await?;
            match refusal {
                None => ok(got, what)?,
                Some(code) => denied(got, &broken(code), what)?,
            }
        }
        let unit = fix.started(0).await?;
        denied(fix.send(0, fix.changes(0, rate_to(names, unit, ABOVE_CEILING)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a change of the rate past the ceiling")?;
        denied(fix.send(0, fix.changes(0, ceiling_to(names, unit, 14_501_234)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a change of the ceiling to 1450.1234, below the rate")?;
        ok(fix.send(0, fix.changes(0, ceiling_to(names, unit, 14_501_235)?)?).await?, "a change of the ceiling to 1450.1235, above the rate")?;
        is(&fix.last(0, unit, names.ceiling).await?, 14_501_235, CEILING, "the ceiling")?;
        is(&fix.last(0, unit, names.rate).await?, GOOD_RATE, RATE, "the rate")?;
        support::say!("correct: decimal order: 9 starts judged (4 held, 5 refused JG1303, JG1304, JG1306 by their codes), 3 changes (2 refused JG1303, 1 held)");
        Ok(())
    })
}

// ---- immutable (bar 1) ----

#[test]
fn immutable_order_a_refused_decimal_rule_writes_no_row_and_a_stored_ceiling_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let unit = fix.started(0).await?;
        let before = fix.counts(0).await?;
        denied(fix.send(0, fix.changes(0, rate_to(names, unit, ABOVE_CEILING)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a change past the ceiling")?;
        denied(fix.send(0, fix.starts(0, &start(names, 0, GOOD_CEILING)?)?).await?, &broken(OperatorRefusal::MustBeGreater), "a start at 0")?;
        let after = fix.counts(0).await?;
        if before != after {
            return Err(Failure::unequal("the unit and fact rows before the refused acts and after them", &before, &after));
        }
        is(&fix.last(0, unit, names.rate).await?, GOOD_RATE, RATE, "the rate after the refusals")?;
        let clean = fix.lane.walls.verify(fix.writer(0)?, &Publication::Nothing).await?;
        if !clean.findings().is_empty() {
            return Err(Failure::unequal("the findings of a clean wall", "none", clean.findings()));
        }
        let pool = PgPoolOptions::new().max_connections(2).connect(&fix.lane.url).await?;
        let forged = decimal(1, CEILING)?.encode();
        let mut update = Query::update();
        let statement = update
            .table(store::record::fact::FactColumn::Table)
            .value(store::record::fact::FactColumn::Value, Expr::val(Cell::Bytes(forged).value()))
            .and_where(Expr::col(store::record::fact::FactColumn::Unit).eq(Expr::val(Cell::Id(unit).value())))
            .and_where(Expr::col(store::record::fact::FactColumn::Attribute).eq(Expr::val(Cell::Id(names.ceiling).value())));
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        pool.close().await;
        let report = fix.lane.walls.verify(fix.writer(0)?, &Publication::Nothing).await?;
        support::say!("immutable: decimal order: 2 refused acts wrote no row; the ceiling forged to 0.0001 around the engine on {} rows: findings {}", done.rows_affected(), report.findings().len());
        if done.rows_affected() == 1 && !report.findings().is_empty() { Ok(()) } else { Err(Failure::unequal("the rows touched and the findings, one row and at least one finding", &1_i32, &(done.rows_affected(), report.findings()))) }
    })
}

// ---- deterministic (bar 2) ----

#[test]
fn deterministic_order_a_replay_of_acts_judged_by_decimal_rules_gives_the_same_outcomes_and_rows_and_the_reversed_order_differs() -> Result<(), Failure> {
    run(async {
        let fix = fixture(3).await?;
        let names = &fix.names;
        let good = start(names, GOOD_RATE, GOOD_CEILING)?;
        let unit = good.unit();
        let both = Changing::new(unit).stating(asked(names.rate, decimal(RAISED_RATE, RATE)?)).stating(asked(names.ceiling, decimal(RAISED_CEILING, CEILING)?));
        let list = vec![
            fix.starts(0, &good)?,
            fix.starts(0, &start(names, ABOVE_CEILING, GOOD_CEILING)?)?,
            fix.changes(0, rate_to(names, unit, RAISED_RATE)?)?,
            fix.changes(0, both)?,
            fix.starts(0, &start(names, 0, GOOD_CEILING)?)?,
            fix.starts(0, &start(names, 1, 9_999)?)?,
        ];
        let kept = fix.kept(0)?;
        let mut outcomes = vec![kept.outcome.clone()];
        outcomes.extend(fix.setup_outcomes.first().ok_or_else(|| Failure::missing("outcomes of the first wall's setup", &fix.setup_outcomes))?.iter().cloned());
        for sent in &list {
            outcomes.push(fix.send(0, sent.clone()).await??);
        }
        let names_of: Vec<&str> = outcomes.iter().map(outcome_name).collect();
        support::say!("deterministic: decimal order: the first run's outcomes {names_of:?}");
        let first = fix.image(0).await?;
        let by = recorded(&fix.lane.walls, fix.writer(0)?).await?;
        let second = fix.lane.sharing().await?;
        let again = second.refound(&kept.world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut replayed = vec![kept.outcome.clone()];
        for sent in fix.setup.first().ok_or_else(|| Failure::missing("setup of the first wall", "the scene"))?.iter().chain(&list) {
            replayed.push(again.apply(sent.clone()).await.map_err(|refusal| Failure::from(refusal).within("the replay of an act"))?);
        }
        if outcomes != replayed {
            return Err(Failure::unequal("the replay's answers to the acts of the first run", &outcomes, &replayed));
        }
        let left = image(&second.walls, &again).await?;
        if first != left {
            return Err(Failure::unequal("the rows the replay holds, those of the first run", &first, &left));
        }
        let (forward, mirror) = (fix.started(1).await?, fix.started(2).await?);
        let mut forward_names = Vec::new();
        for sent in [fix.changes(1, ceiling_to(names, forward, RAISED_CEILING)?)?, fix.changes(1, rate_to(names, forward, RAISED_RATE)?)?] {
            forward_names.push(outcome_name(&fix.send(1, sent).await??));
        }
        let mut backward_names = Vec::new();
        for sent in [fix.changes(2, rate_to(names, mirror, RAISED_RATE)?)?, fix.changes(2, ceiling_to(names, mirror, RAISED_CEILING)?)?] {
            backward_names.push(outcome_name(&fix.send(2, sent).await??));
        }
        let (ahead, behind) = (fix.last(1, forward, names.rate).await?, fix.last(2, mirror, names.rate).await?);
        support::say!("deterministic: decimal order: ceiling then rate {forward_names:?} leaves {ahead:?}; rate then ceiling {backward_names:?} leaves {behind:?}");
        is(&ahead, RAISED_RATE, RATE, "the rate forward")?;
        is(&behind, GOOD_RATE, RATE, "the rate reversed")?;
        if forward_names == ["applied", "applied"] && backward_names == ["refused", "applied"] { Ok(()) } else { Err(Failure::unequal("the outcomes forward and reversed", &(["applied", "applied"], ["refused", "applied"]), &(forward_names, backward_names))) }
    })
}

// ---- ssot (bar 3) ----

/// The versions of the kind the wall's sealed acts carry, read back from its action facts rows through the kind codec.
async fn carried_versions(fix: &Fix, wall: usize) -> Result<Vec<Version<Entity>>, Failure> {
    let writer = fix.writer(wall)?;
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&fix.lane.walls, writer, store::action::fact::Column::Table).await?;
    let carried: Vec<&action::fact::Row<'static, Read>> = facts.iter().filter(|fact| Carried::owns(fact.fact().attribute())).collect();
    let actions: BTreeSet<Uuid> = carried.iter().map(|fact| fact.action()).collect();
    let mut read_back = Vec::new();
    for action in actions {
        let values: BTreeMap<Uuid, FactValue> = carried.iter().filter(|fact| fact.action() == action).map(|fact| (fact.fact().attribute(), fact.fact().value().clone())).collect();
        let restored = Carried::stored(writer.wall(), Uuid::nil(), values.iter().map(|(attribute, value)| (*attribute, value)))?;
        let row = restored.row();
        if row.name() == KIND {
            match row.held() {
                engine::kind_rules::kinds::Held::Entity(version) => read_back.push(version.clone()),
                other @ (engine::kind_rules::kinds::Held::Agent(_) | engine::kind_rules::kinds::Held::Membership(_) | engine::kind_rules::kinds::Held::Operation(_) | engine::kind_rules::kinds::Held::Transaction(_) | engine::kind_rules::kinds::Held::Trigger(_)) => return Err(Failure::unequal("what the kind reads back as", "an entity version", other).within(KIND)),
            }
        }
    }
    Ok(read_back)
}

#[test]
fn ssot_order_the_rules_a_wall_holds_are_the_declared_ones_read_back_from_its_sealed_act_and_its_facts_are_what_history_rebuilds() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let writer = fix.writer(0)?;
        let [stored] = <[Version<Entity>; 1]>::try_from(carried_versions(&fix, 0).await?).map_err(|held| Failure::unequal("the count of carried versions of the kind", &1_i32, &held))?;
        let declared = kind(names)?;
        if stored.body().rules() != declared.rules() {
            return Err(Failure::unequal("the rules the wall's sealed act reads back", declared.rules(), stored.body().rules()));
        }
        let unit = fix.started(0).await?;
        ok(fix.send(0, fix.changes(0, ceiling_to(names, unit, RAISED_CEILING)?)?).await?, "the ceiling raised")?;
        ok(fix.send(0, fix.changes(0, rate_to(names, unit, RAISED_RATE)?)?).await?, "the rate raised")?;
        let history = fix.history(0, unit).await?;
        let mut rebuilt: Vec<(Uuid, FactValue)> = Vec::new();
        for row in &history {
            rebuilt.retain(|(attribute, _value)| *attribute != row.attribute());
            if matches!(row.stance(), Stance::Assert) {
                rebuilt.push((row.attribute(), row.value().clone()));
            }
        }
        rebuilt.sort_by_key(|(attribute, _value)| *attribute);
        let current = fix.lane.walls.current_facts(writer, unit).await?;
        let units: BTreeSet<Uuid> = current.iter().map(FactRow::unit).collect();
        if units.len() != 1 || !units.contains(&unit) {
            return Err(Failure::unequal("the units the writer holds facts of", &[unit], &units));
        }
        let mut now: Vec<(Uuid, FactValue)> = current.iter().filter(|row| matches!(row.stance(), Stance::Assert)).map(|row| (row.attribute(), row.value().clone())).collect();
        now.sort_by_key(|(attribute, _value)| *attribute);
        if now != rebuilt {
            return Err(Failure::unequal("the facts the writer holds, those the history rebuilds", &rebuilt, &now));
        }
        let value_of = |attribute: Uuid| now.iter().find(|(held, _value)| *held == attribute).map(|(_attribute, value)| value.clone()).ok_or_else(|| Failure::missing("value held of the attribute", &attribute));
        let (rate, ceiling) = (held(&value_of(names.rate)?)?, held(&value_of(names.ceiling)?)?);
        support::say!("ssot: decimal order: the sealed act reads back {} rules equal to the declared; the writer holds rate {rate:?} and ceiling {ceiling:?}, as {} history rows rebuild", declared.rules().each().count(), history.len());
        if rate.compare(&ceiling) == Ordering::Less { Ok(()) } else { Err(Failure::unequal("the rate held now, below the ceiling", &ceiling, &rate)) }
    })
}

// ---- connected (bar 4) ----

#[test]
fn connected_order_a_decimal_rule_reads_only_a_decimal_fact_of_a_started_unit_and_refuses_one_missing_or_of_another_type() -> Result<(), Failure> {
    run(async {
        let mut fix = fixture(1).await?;
        let typed = fix.wall(&StatedLimits::number(0, 10_000_000_000)).await?;
        let names = fix.names.clone();
        let before = fix.counts(0).await?;
        denied(fix.send(0, fix.changes(0, rate_to(&names, attribute::issue(), GOOD_RATE)?)?).await?, &Cause::of_record(RecordRefusal::UnitUnknown), "a rate of a unit never started")?;
        let missing = opened(&names)?.stating(asked(names.rate, decimal(GOOD_RATE, RATE)?));
        denied(fix.send(0, fix.starts(0, &missing)?).await?, &broken(OperatorRefusal::FactMissing), "a start with no ceiling for the rule to read")?;
        let after = fix.counts(0).await?;
        if after != before {
            return Err(Failure::unequal("the unit and fact rows after the refused acts", &before, &after));
        }
        let number = opened(&names)?.stating(asked(names.rate, decimal(GOOD_RATE, RATE)?)).stating(asked(names.ceiling, FactValue::number(GOOD_CEILING)));
        let typed_before = fix.counts(typed).await?;
        denied(fix.send(typed, fix.starts(typed, &number)?).await?, &broken(OperatorRefusal::FactTypeWrong), "a ceiling declared and stated as a number, read by a decimal rule")?;
        let typed_after = fix.counts(typed).await?;
        if typed_after != typed_before {
            return Err(Failure::unequal("the unit and fact rows after a refused act on the wall that declares the ceiling a number", &typed_before, &typed_after));
        }
        let unit = fix.started(0).await?;
        support::say!("connected: decimal order: an unknown unit refused UnitUnknown, a missing ceiling JG1325, a number ceiling JG1326; the good unit {unit} started");
        Ok(())
    })
}

// ---- enforced (bar 6) ----

#[test]
fn enforced_order_every_decimal_rule_is_met_at_the_one_door_on_a_start_and_on_a_change_that_states_only_the_other_fact() -> Result<(), Failure> {
    run(async {
        let fix = fixture(2).await?;
        let names = &fix.names;
        let unit = fix.started(0).await?;
        let before = fix.counts(0).await?;
        denied(fix.send(0, fix.starts(0, &start(names, ABOVE_CEILING, GOOD_CEILING)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a start past the ceiling")?;
        denied(fix.send(0, fix.changes(0, ceiling_to(names, unit, 14_501_234)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a change of the ceiling alone, which leaves the rate above it")?;
        match fix.send(0, fix.starts(1, &start(names, GOOD_RATE, GOOD_CEILING)?)?).await? {
            Ok(Outcome::Unproven(_)) | Err(_) => {}
            other => return Err(Failure::unequal("a start signed by another wall's origin", "Unproven or an error", &other)),
        }
        let after = fix.counts(0).await?;
        support::say!("enforced: decimal order: 3 entries kept out at the one door, units and facts {before:?} before and {after:?} after");
        if before == after { Ok(()) } else { Err(Failure::unequal("the unit and fact rows before the refused acts and after them", &before, &after)) }
    })
}

// ---- atomic (bar 7) ----

#[test]
fn atomic_order_a_start_that_meets_the_decimal_rules_beside_one_that_breaks_them_in_one_act_leaves_neither() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let (good, bad) = (start(names, GOOD_RATE, GOOD_CEILING)?, start(names, ABOVE_CEILING, GOOD_CEILING)?);
        let before = fix.counts(0).await?;
        denied(fix.send(0, command(&fix.kept(0)?.world, "two starts")?.starting(good.clone()).starting(bad)).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a good start and one past the ceiling in one act")?;
        let after = fix.counts(0).await?;
        if after != before {
            return Err(Failure::unequal("the unit and fact rows after a refused act, none of its good start", &before, &after));
        }
        ok(fix.send(0, fix.starts(0, &good)?).await?, "the good start alone")?;
        let (first, second) = (fix.started(0).await?, fix.started(0).await?);
        let facts = fix.facts(0).await?.len();
        let two = command(&fix.kept(0)?.world, "two changes")?.changing(ceiling_to(names, first, RAISED_CEILING)?).changing(rate_to(names, second, 0)?);
        denied(fix.send(0, two).await?, &broken(OperatorRefusal::MustBeGreater), "a good change and a rate of 0 in one act")?;
        let left = fix.facts(0).await?.len();
        if left != facts {
            return Err(Failure::unequal("the fact rows after a refused act, none of its good change", &facts, &left));
        }
        is(&fix.last(0, first, names.ceiling).await?, GOOD_CEILING, CEILING, "the ceiling of the first unit")?;
        ok(fix.send(0, fix.changes(0, ceiling_to(names, first, RAISED_CEILING)?)?).await?, "the good change alone")
    })
}

// ---- isolated (bar 8) ----

#[test]
fn isolated_order_decimal_rules_judged_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(async {
        let fix = fixture(2).await?;
        let names = &fix.names;
        let theirs = start(names, AT_CEILING, GOOD_CEILING)?;
        ok(fix.send(1, fix.starts(1, &theirs)?).await?, "wall B starts a unit at its ceiling")?;
        let before = fix.image(1).await?;
        let mine = fix.started(0).await?;
        denied(fix.send(0, fix.starts(0, &start(names, ABOVE_CEILING, GOOD_CEILING)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "wall A refuses a start past the ceiling")?;
        ok(fix.send(0, fix.changes(0, ceiling_to(names, mine, 14_501_235)?)?).await?, "wall A lowers its ceiling to just above its rate")?;
        denied(fix.send(0, fix.changes(0, ceiling_to(names, theirs.unit(), RAISED_CEILING)?)?).await?, &Cause::of_record(RecordRefusal::UnitUnknown), "wall A changes the ceiling of wall B's unit")?;
        is(&fix.last(1, theirs.unit(), names.rate).await?, AT_CEILING, RATE, "wall B's rate")?;
        support::say!("isolated: decimal order: wall A applied 2 and refused 2; wall B's record is unchanged");
        let after = fix.image(1).await?;
        if before == after { Ok(()) } else { Err(Failure::unequal("wall B's record after the acts of wall A", &before, &after)) }
    })
}

// ---- concurrent (bar 9) ----

#[test]
fn concurrent_order_a_rate_raise_and_a_ceiling_raise_race_on_one_unit_in_twenty_rounds_and_the_rule_holds_after_each() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let (mut ceiling_first, mut rate_first) = (0_u32, 0_u32);
        for round in 1..=20_u32 {
            let unit = fix.started(0).await?;
            let barrier = Arc::new(Barrier::new(2));
            let mut tasks = Vec::new();
            for sent in [fix.changes(0, rate_to(names, unit, RAISED_RATE)?)?, fix.changes(0, ceiling_to(names, unit, RAISED_CEILING)?)?] {
                let (writer, barrier) = (fix.writer(0)?.clone(), Arc::clone(&barrier));
                tasks.push(tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    writer.apply(sent).await
                }));
            }
            let mut results = Vec::new();
            for task in tasks {
                results.push(task.await?);
            }
            let [rate, ceiling] = <[_; 2]>::try_from(results).map_err(|left| Failure::unequal("the count of answers to two callers", &2_i32, &left))?;
            ok(ceiling, &format!("round {round}: the ceiling raise"))?;
            match rate {
                Ok(Outcome::Applied(_)) => {
                    ceiling_first = ceiling_first.checked_add(1).ok_or(Failure::overflow("a count of rounds or units"))?;
                    is(&fix.last(0, unit, names.rate).await?, RAISED_RATE, RATE, &format!("round {round}: the rate"))?;
                }
                other => {
                    denied(other, &broken(OperatorRefusal::MustBeLessOrEqual), &format!("round {round}: the rate raise, judged before the ceiling raise"))?;
                    rate_first = rate_first.checked_add(1).ok_or(Failure::overflow("a count of rounds or units"))?;
                    is(&fix.last(0, unit, names.rate).await?, GOOD_RATE, RATE, &format!("round {round}: the rate"))?;
                }
            }
            let (held_rate, held_ceiling) = (fix.last(0, unit, names.rate).await?, fix.last(0, unit, names.ceiling).await?);
            if held_rate.compare(&held_ceiling) == Ordering::Greater {
                return Err(Failure::unequal("the stored rate, at most the stored ceiling", &held_ceiling, &held_rate).within(&("round", round)));
            }
        }
        support::say!("concurrent: decimal order: 20 rounds, ceiling judged first {ceiling_first}, rate judged first {rate_first} (refused JG1303); each ask one outcome, no deadlock");
        Ok(())
    })
}

// ---- audited (bar 10) ----

#[test]
fn audited_order_every_act_a_decimal_rule_applied_or_refused_shows_its_agent_its_outcome_with_the_operators_code_and_its_reason() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let writer = fix.writer(0)?;
        let good = start(names, GOOD_RATE, GOOD_CEILING)?;
        let mut acts: Vec<(Uuid, Recorded<Cause>, &str)> = Vec::new();
        acts.push((applied(fix.send(0, fix.starts(0, &good)?).await?, "the good start")?.transaction(), Recorded::Applied, "applied start"));
        for (sent, cause, what) in [
            (fix.starts(0, &start(names, ABOVE_CEILING, GOOD_CEILING)?)?, broken(OperatorRefusal::MustBeLessOrEqual), "refused start JG1303"),
            (fix.changes(0, rate_to(names, good.unit(), 0)?)?, broken(OperatorRefusal::MustBeGreater), "refused change JG1304"),
            (fix.starts(0, &start(names, 1, 9_999)?)?, broken(OperatorRefusal::MustBeBetween), "refused start JG1306"),
        ] {
            acts.push((refused(fix.send(0, sent).await?, &cause, what)?.transaction(), Recorded::Refused(cause), what));
        }
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&fix.lane.walls, writer, store::transaction::Column::Table).await?;
        let held = triggers(&fix.lane.walls, writer).await?;
        for (id, outcome, what) in acts {
            let header = headers.iter().find(|header| header.id() == id).ok_or_else(|| Failure::missing("transaction row of the act", &(what, id)))?;
            let own_trigger = held.iter().find(|each| each.id() == header.trigger()).ok_or_else(|| Failure::missing("trigger row of the act", &(what, header.trigger())))?;
            support::say!("audited: decimal order: {what}: outcome {:?}, reason {:?}, agent {}", header.outcome(), header.reason(), own_trigger.agent());
            if header.outcome() != outcome {
                return Err(Failure::unequal("the outcome the record holds", &outcome, &header.outcome()).within(what));
            }
            if own_trigger.agent() != fix.kept(0)?.world.agent || header.reason().is_empty() {
                return Err(Failure::unequal("the act's agent, with a reason that is not empty", &fix.kept(0)?.world.agent, &(own_trigger.agent(), header.reason())).within(what));
            }
        }
        Ok(())
    })
}

// ---- compatibility (bar 12) ----

#[test]
fn compatibility_order_is_not_applicable_before_a_first_release() -> Result<(), Failure> {
    let version = env!("CARGO_PKG_VERSION");
    if version.starts_with("0.") { Ok(()) } else { Err(Failure::unequal("the engine's version, before the first release that makes compatibility required", "0.", version)) }
}

// ---- load (bar 14) ----

/// What runs here: 5,000 starts, each judged by the three decimal rules, in acts of 100 by 8 callers, each read back exact, and
/// 500 starts past the ceiling refused one act each, each timed. The cell's limits (10 companies, 200,000 units) are not run.
#[test]
fn load_order_five_thousand_units_each_judged_by_three_decimal_rules_are_written_and_read_back_exact() -> Result<(), Failure> {
    const PER_ACT: usize = 100;
    const CALLERS: usize = 8;
    const UNITS: usize = 5_000;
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
                    let mut sent = command(&fix.kept(0)?.world, "starts banded units")?;
                    for line in 0..PER_ACT {
                        let rate = i64::try_from(act.checked_mul(PER_ACT).and_then(|before| before.checked_add(line)).and_then(|place| place.checked_add(1)).ok_or(Failure::overflow("a rate"))?)?;
                        let each = start(&fix.names, rate, GOOD_CEILING)?;
                        units.push((each.unit(), rate));
                        sent = sent.starting(each);
                    }
                    ok(fix.send(0, sent).await?, "an act of 100 starts")?;
                }
                Ok::<Vec<(Uuid, i64)>, Failure>(units)
            }));
        }
        let mut started = Vec::new();
        for caller in callers {
            started.extend(caller.await??);
        }
        let wrote = made.elapsed().as_millis();
        let refusing = Instant::now();
        for _each in 0..REFUSED {
            denied(fix.send(0, fix.starts(0, &start(&fix.names, ABOVE_CEILING, GOOD_CEILING)?)?).await?, &broken(OperatorRefusal::MustBeLessOrEqual), "a start past the ceiling")?;
        }
        let refusals = refusing.elapsed().as_millis();
        let reading = Instant::now();
        let stored = fix.facts(0).await?;
        let read = reading.elapsed().as_millis();
        let by_unit: BTreeMap<Uuid, &FactRow<Read>> = stored.iter().filter(|row| row.attribute() == fix.names.rate).map(|row| (row.unit(), row)).collect();
        let mut wrong = 0_usize;
        for (unit, rate) in &started {
            if by_unit.get(unit).is_none_or(|row| held(row.value()).and_then(|found| is(&found, *rate, RATE, "a loaded rate")).is_err()) {
                wrong = wrong.checked_add(1).ok_or(Failure::overflow("a count of rounds or units"))?;
            }
        }
        let count = u128::try_from(started.len())?;
        let per_second = count.checked_mul(1_000).and_then(|scaled| scaled.checked_div(wrote)).ok_or_else(|| Failure::missing("time the writes took, in whole milliseconds", &wrote))?;
        support::say!(
            "load: decimal order: {count} units each judged by 3 decimal rules in {wrote} ms ({per_second} a second, {CALLERS} callers, {PER_ACT} an act); {REFUSED} starts past the ceiling refused in {refusals} ms; {} fact rows read back in {read} ms, {wrong} not exact",
            stored.len()
        );
        if started.len() == UNITS && wrong == 0 { Ok(()) } else { Err(Failure::unequal("the units started and those not read back exact", &(UNITS, 0_i32), &(started.len(), wrong))) }
    })
}

pub(crate) fn command(world: &World, reason: &str) -> Result<Command, Failure> {
    Ok(Command::new(world.received()?, String::from(reason), Vec::new())?)
}


impl Writers for Fix {
    fn writer(&self, wall: usize) -> Result<&Writer, Failure> {
        Ok(&self.kept(wall)?.writer)
    }
}
