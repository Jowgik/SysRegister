//! The bars every property is held to the same way, written once over an `Item`: a command that applies, one the rule refuses with its
//! cause, one that mixes the two in a single act, and, for a series, two that race. Each bar function is run by a test of the property
//! named by the bar.

use crate::common::{Image, image, ok, recorded, rows, shown, trigger_of, triggers};
use crate::scene::{Scene, kind_of, text, unheld_version};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::outcome::Outcome;
use engine::writer::Clock;
use record::fact::FactRow;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use seal::publish::Publication;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use store::stored::Cell;
use tokio::sync::Barrier;
use transaction::outcome::Outcome as Recorded;
use unit::shelf::Class;

/// A command, the unit it is about, the kind of that unit and the agent that signs it.
pub(crate) struct Made {
    pub(crate) command: Command,
    pub(crate) unit: Uuid,
    pub(crate) agent: Uuid,
}

/// Two commands of one act that disagree: the act refused whole, the units it must leave unwritten, and the good part alone.
pub(crate) struct Mixed {
    pub(crate) command: Command,
    pub(crate) cause: Cause,
    pub(crate) untouched: Vec<Uuid>,
    pub(crate) good_alone: Command,
}

pub(crate) trait Item: Sized {
    const NAME: &'static str;
    /// The kind of the unit a made command is about, and the kind whose second version drops the rule.
    const KIND: &'static str;
    const UPGRADES: &'static str;
    /// A command that applies.
    async fn good(scene: &Scene) -> Result<Made, String>;
    /// A command the rule refuses, with its cause.
    async fn bad(scene: &Scene) -> Result<(Made, Cause), String>;
    async fn mixed(scene: &Scene) -> Result<Mixed, String>;
    /// Two commands that race and of which exactly one applies, with the refusal of the other.
    async fn racers(scene: &Scene) -> Result<Option<(Command, Command, Cause)>, String>;
}

pub(crate) async fn units(scene: &Scene) -> Result<Vec<Start<Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::record::start::StartColumn::Table).await
}

pub(crate) async fn facts(scene: &Scene) -> Result<Vec<FactRow<Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await
}

pub(crate) async fn imaged(scene: &Scene) -> Result<Image, String> {
    image(&scene.lane.walls, &scene.writer).await
}

pub(crate) async fn immutable<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let good = I::good(&scene).await?;
    scene.applies(good.command, "a good act").await?;
    let (bad, cause) = I::bad(&scene).await?;
    let (units_before, facts_before) = (units(&scene).await?.len(), facts(&scene).await?.len());
    scene.refuses(bad.command, cause, "a bad act").await?;
    if units_before != units(&scene).await?.len() || facts_before != facts(&scene).await?.len() {
        return Err(String::from("a refused act wrote a unit or a fact row"));
    }
    let clean = scene.lane.walls.verify(&scene.writer, &Publication::Nothing).await.map_err(shown)?;
    if !clean.findings().is_empty() {
        return Err(format!("a clean wall gave {:?}", clean.findings()));
    }
    let pool = PgPoolOptions::new().max_connections(2).connect(&scene.lane.url).await.map_err(shown)?;
    let mut update = Query::update();
    let statement = update
        .table(store::record::fact::FactColumn::Table)
        .value(store::record::fact::FactColumn::Value, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
        .and_where(Expr::col(store::record::fact::FactColumn::Unit).eq(Expr::val(Cell::Id(good.unit).value())));
    let (sql, values) = statement.build(PostgresQueryBuilder);
    let mut query = sqlx::query(&sql);
    for value in values.0 {
        query = engine::bind::Param::of(value).map_err(shown)?.bind(query);
    }
    let done = query.execute(&pool).await.map_err(shown)?;
    pool.close().await;
    let report = scene.lane.walls.verify(&scene.writer, &Publication::Nothing).await.map_err(shown)?;
    // Each item's unit states a number at one of its two commits, so the forged bytes are no number there and that version gives no
    // leaf; the other commit's leaf is another.
    let refused = |commit| Finding::RowRefused { commit, table: SealTable::UnitVersions, refusal: engine::refusal::Refusal::Record(RecordRefusal::Unit(base::refusal::Refusal::ValueBytesWrongLength)) };
    let want: Vec<Finding<engine::refusal::Refusal>> = if I::NAME == "g16" {
        vec![Finding::RowChanged { commit: 17, table: SealTable::UnitVersions }, Finding::RowChanged { commit: 19, table: SealTable::UnitVersions }]
    } else if I::NAME == "g02" {
        vec![refused(17), Finding::RowChanged { commit: 19, table: SealTable::UnitVersions }]
    } else if I::NAME == "g18" {
        vec![refused(18), Finding::RowChanged { commit: 21, table: SealTable::UnitVersions }]
    } else {
        return Err(format!("no exact findings are written for item {}", I::NAME));
    };
    println!("immutable: {}: forged {} fact rows around the engine: findings {:?}", I::NAME, done.rows_affected(), report.findings());
    if done.rows_affected() > 0 && report.findings() == want.as_slice() { Ok(()) } else { Err(format!("rows {}, findings {:?}, want {want:?}", done.rows_affected(), report.findings())) }
}

pub(crate) async fn deterministic<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let good = I::good(&scene).await?;
    let (bad, cause) = I::bad(&scene).await?;
    let (second_good, second_bad) = (I::good(&scene).await?, I::bad(&scene).await?);
    // Prepared before the restart: the setup acts they need are applied; the commands themselves are not.
    let by = recorded(&scene.lane.walls, &scene.writer).await?;
    let _closed = scene.writer.close().await.map_err(shown)?;
    let service: Arc<dyn engine::keys::KeyService> = scene.lane.keys.clone();
    let walls = engine::walls::Walls::connect(&scene.lane.url, 4, service, crate::common::unsigned()).await.map_err(shown)?;
    let restarted = walls.open(&by, Clock::System).await.map_err(shown)?;
    crate::common::ok(restarted.apply(good.command.clone()).await, "after a restart (memory read from the record), the good act")?;
    crate::common::denied(restarted.apply(bad.command.clone()).await, cause.clone(), "after a restart, the bad act")?;
    println!("deterministic: {}: a writer opened again from the record answers as the first did: good applied, bad {}", I::NAME, cause.code());
    drop(restarted);
    let _unused = (second_good, second_bad);
    Ok(())
}

pub(crate) async fn replay<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    for _each in 0..2 {
        let good = I::good(&scene).await?;
        scene.applies(good.command, "a good act").await?;
        let (bad, cause) = I::bad(&scene).await?;
        scene.refuses(bad.command, cause, "a bad act").await?;
    }
    let log = scene.log.lock().map_err(shown)?.clone();
    let first = imaged(&scene).await?;
    let by = recorded(&scene.lane.walls, &scene.writer).await?;
    let mut all = vec![scene.world.founded()?];
    all.extend(log.iter().map(|(_command, outcome)| outcome.clone()));
    let second_lane = scene.lane.sharing().await?;
    let again = second_lane.refound(&scene.world, &by, Clock::Replay(all)).await?;
    let mut outcomes = Vec::new();
    for (command, _was) in &log {
        outcomes.push(again.apply(command.clone()).await.map_err(shown)?);
    }
    let was: Vec<Outcome> = log.iter().map(|(_command, outcome)| outcome.clone()).collect();
    if outcomes != was {
        return Err(String::from("the replay gave other outcomes"));
    }
    if first != image(&second_lane.walls, &again).await? {
        return Err(String::from("the replay gave other rows"));
    }
    let refused = outcomes.iter().filter(|outcome| !matches!(outcome, Outcome::Applied(_))).count();
    println!("deterministic: {}: {} acts replayed on a second database, {refused} refused, the same outcomes and the same rows", I::NAME, outcomes.len());
    Ok(())
}

pub(crate) async fn ssot<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let good = I::good(&scene).await?;
    scene.applies(good.command, "a good act").await?;
    let (bad, cause) = I::bad(&scene).await?;
    scene.refuses(bad.command, cause, "the bad act under version 1").await?;
    let before = units(&scene).await?;
    scene.upgrade(I::UPGRADES).await?;
    let after = units(&scene).await?;
    let (again, _cause) = I::bad(&scene).await?;
    scene.applies(again.command, "the same kind of act under version 2, the one declaration changed").await?;
    let held = after.iter().find(|row| row.unit() == good.unit).map(|row| (row.under().name().to_owned(), row.under().version()));
    println!("ssot: {}: the unit row holds {held:?} after the move to version 2; unit rows before {} after {}", I::NAME, before.len(), after.len());
    if before == after && held == Some((I::KIND.to_owned(), 1)) { Ok(()) } else { Err(format!("the move touched a unit row: {held:?}")) }
}

pub(crate) async fn connected<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let good = I::good(&scene).await?;
    scene.applies(good.command, "a good act").await?;
    let held = units(&scene).await?.iter().find(|row| row.unit() == good.unit).map(|row| (row.under().name().to_owned(), row.under().version()));
    println!("connected: {}: the unit row holds {held:?}", I::NAME);
    if held != Some((I::KIND.to_owned(), 1)) {
        return Err(format!("the unit holds {held:?}"));
    }
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&scene.lane.walls, &scene.writer, store::action::fact::Column::Table).await?;
    let [_act, _project, _name, _version, class_attribute, _body] = support::project::carried_attributes()?;
    let mut classes = Vec::new();
    for fact in facts.iter().filter(|fact| fact.fact().attribute() == class_attribute) {
        classes.push(i64::from_be_bytes(<[u8; 8]>::try_from(fact.fact().value().encode().as_slice()).map_err(shown)?));
    }
    if !classes.contains(&Class::Entity.number()) {
        return Err(String::from("no act of the wall carries an entity kind"));
    }
    let stranger = Starting::of_version(&unheld_version("no such kind", 1, kind_of(&scene.names, I::KIND, 1)?.body())?).map_err(shown)?;
    scene.refuses(scene.world.starts(&stranger)?, Cause::Kind(engine::kind_rules::refusal::Rule::UnitOfNoKindInForce), "a kind the wall does not hold").await?;
    let above = Starting::of_version(&kind_of(&scene.names, I::KIND, 2)?).map_err(shown)?;
    scene.refuses(scene.world.starts(&above)?, Cause::Kind(engine::kind_rules::refusal::Rule::UnitOfNoKindInForce), "a version the wall never took").await?;
    scene.refuses(scene.maker_states(base::id::issue(), text(scene.names.state, "open")?)?, Cause::of_record(RecordRefusal::UnitUnknown), "a change of a unit never started").await?;
    let _kinded = kind_of(&scene.names, I::KIND, 1)?;
    Ok(())
}

pub(crate) async fn enforced<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let other = Scene::on(scene.lane.sharing().await?).await?;
    let (bad, cause) = I::bad(&scene).await?;
    let before = units(&scene).await?.len();
    scene.refuses(bad.command, cause, "the bad act at the one door").await?;
    match scene.send(other.world.command("an act of another wall's origin", Vec::new())?).await {
        Ok(Outcome::Unproven(_)) | Err(_) => {}
        got => return Err(format!("an act proven by another wall's origin: {got:?}")),
    }
    let after = units(&scene).await?.len();
    println!("enforced: {}: the refused act and a foreign act wrote no unit: rows {before} then {after}", I::NAME);
    if before == after { Ok(()) } else { Err(String::from("a refused act wrote a unit")) }
}

pub(crate) async fn atomic<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let mixed = I::mixed(&scene).await?;
    let before = facts(&scene).await?;
    scene.refuses(mixed.command, mixed.cause, "a good part and a bad part in one act").await?;
    let after = facts(&scene).await?;
    let wrote = after.iter().filter(|row| mixed.untouched.contains(&row.unit())).count() != before.iter().filter(|row| mixed.untouched.contains(&row.unit())).count();
    if wrote || before.len() != after.len() {
        return Err(String::from("a refused act left a fact row of its good part"));
    }
    scene.applies(mixed.good_alone, "the good part alone, its unit unmoved by the refused act").await?;
    println!("atomic: {}: the refused act wrote no fact row ({} before and after); the good part alone applied", I::NAME, before.len());
    Ok(())
}

pub(crate) async fn isolated<I: Item>() -> Result<(), String> {
    let first = Scene::new().await?;
    let second = Scene::on(first.lane.sharing().await?).await?;
    let stranger = I::good(&second).await?;
    second.applies(stranger.command, "wall B acts").await?;
    let before = imaged(&second).await?;
    let good = I::good(&first).await?;
    first.applies(good.command, "wall A acts").await?;
    let (bad, cause) = I::bad(&first).await?;
    first.refuses(bad.command, cause, "wall A refuses").await?;
    first.refuses(first.maker_states(stranger.unit, text(first.names.state, "open")?)?, Cause::of_record(RecordRefusal::UnitUnknown), "wall A changes a unit of wall B").await?;
    if before == imaged(&second).await? { Ok(()) } else { Err(String::from("acts of wall A changed wall B's record")) }
}

pub(crate) async fn concurrent<I: Item>() -> Result<(), String> {
    let scene = Arc::new(Scene::new().await?);
    let mut raced = 0_usize;
    for round in 1..=20_usize {
        let (good, (bad, cause)) = (I::good(&scene).await?, I::bad(&scene).await?);
        let barrier = Arc::new(Barrier::new(2));
        let mut tasks = Vec::new();
        for command in [good.command, bad.command] {
            let (writer, barrier) = (scene.writer.clone(), Arc::clone(&barrier));
            tasks.push(tokio::spawn(async move {
                let _wait = barrier.wait().await;
                writer.apply(command).await
            }));
        }
        let mut results = Vec::new();
        for task in tasks {
            results.push(task.await.map_err(shown)?);
        }
        let [good_result, bad_result] = <[_; 2]>::try_from(results).map_err(|left| format!("{left:?}"))?;
        ok(good_result, &format!("round {round}: the good act"))?;
        crate::common::denied(bad_result, cause, &format!("round {round}: the bad act"))?;
        if let Some((left, right, lost)) = I::racers(&scene).await? {
            let barrier = Arc::new(Barrier::new(2));
            let mut tasks = Vec::new();
            for command in [left, right] {
                let (writer, barrier) = (scene.writer.clone(), Arc::clone(&barrier));
                tasks.push(tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    writer.apply(command).await
                }));
            }
            let (mut wins, mut losses) = (0_usize, 0_usize);
            for task in tasks {
                match task.await.map_err(shown)? {
                    Ok(Outcome::Applied(_)) => wins = wins.saturating_add(1),
                    Ok(Outcome::Refused(done)) if done.cause() == lost => losses = losses.saturating_add(1),
                    Ok(Outcome::Repeated(done)) if done.cause() == lost => losses = losses.saturating_add(1),
                    other => return Err(format!("round {round}: a racer got {other:?}")),
                }
            }
            if wins != 1 || losses != 1 {
                return Err(format!("round {round}: {wins} applied and {losses} refused"));
            }
            raced = raced.saturating_add(1);
        }
    }
    println!("concurrent: {}: 20 rounds of a good and a bad act behind a barrier, {raced} rounds of two racing acts, one outcome each, no deadlock", I::NAME);
    Ok(())
}

pub(crate) async fn audited<I: Item>() -> Result<(), String> {
    let scene = Scene::new().await?;
    let good = I::good(&scene).await?;
    let done = crate::common::applied(scene.send(good.command).await, "the good act")?;
    let (bad, cause) = I::bad(&scene).await?;
    let refused = match scene.send(bad.command).await {
        Ok(Outcome::Refused(done)) if done.cause() == cause => done.transaction(),
        other => return Err(format!("the bad act: want Refused({cause:?}), got {other:?}")),
    };
    let headers: Vec<transaction::Header<Cause, Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
    let held = triggers(&scene.lane.walls, &scene.writer).await?;
    for (id, outcome, agent, what) in [(done.transaction(), Recorded::Applied, good.agent, "applied"), (refused, Recorded::Refused(cause), bad.agent, "refused")] {
        let header = headers.iter().find(|header| header.id() == id).ok_or_else(|| format!("{what}: no transaction row"))?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, id).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| format!("{what}: no trigger row"))?;
        println!("audited: {}: {what}: outcome {:?}, reason {:?}, agent {}", I::NAME, header.outcome(), header.reason(), named.agent());
        if header.outcome() != outcome || named.agent() != agent || header.reason().is_empty() {
            return Err(format!("{what}: recorded {:?}, agent {}, want {outcome:?}, agent {agent}", header.outcome(), named.agent()));
        }
    }
    Ok(())
}
