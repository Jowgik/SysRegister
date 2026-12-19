//! The fault (gate 7 finding 4): a node of no kind reached the store. Each check begins a node in an act, under the kind the
//! wall holds or under none it holds, and reads what the store holds.

use crate::common::{denied, ok, refused, rows, run, shown, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{ACCOUNT, GROUP, Scene, per_second, p99, text};
use base::fact::FactValue;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use node::fact::Ask;
use node::link::Beginning;
use node::{FactRow as NodeFactRow, Header as NodeHeader};
use record::start::Under;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use sea_query::{Expr, Query};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use store::stored::Cell;
use tokio::sync::Barrier;
use fixture::carry::Project;

/// An account the wall has not started yet, in the state its kind asks of a first account.
fn account_of(scene: &Scene) -> Result<Starting, String> {
    Ok(scene.account_start()?.stating(text(scene.names.state, "active")?))
}

/// The command that starts `first`.
fn starts(scene: &Scene, first: &Starting) -> Result<Command, String> {
    Ok(scene.world.command("starts an account", Vec::new())?.starting(first.clone()))
}

/// An account, started by an act of its own: the node of the next act is begun with it as its first member.
async fn started(scene: &Scene) -> Result<Starting, String> {
    let first = account_of(scene)?;
    ok(scene.writer.apply(starts(scene, &first)?).await, "an account starts")?;
    Ok(first)
}

/// A command that begins a node under `name` at `version` with the started `first` as the node's first member, the node stating
/// the state the group kind asks of a node.
fn begins(scene: &Scene, first: &Starting, name: &str, version: i64) -> Result<Command, String> {
    let command = scene.world.command("begins a node", Vec::new())?;
    let node = Beginning::by(scene.writer.wall(), command.transaction(), 0, first, Under::of(name, version).map_err(shown)?)
        .map_err(shown)?
        .stating(Ask::Fact { attribute: scene.names.node_state, value: FactValue::text("open").map_err(shown)? });
    Ok(command.beginning(node))
}

/// The node rows of the group kind the wall's writer holds: the nodes requests began, never the act nodes and grant nodes the engine writes.
async fn grouped(scene: &Scene) -> Result<usize, String> {
    Ok(nodes(scene).await?.iter().filter(|row| row.under().name() == GROUP).count())
}

/// Every node row the wall's writer holds, read back.
async fn nodes(scene: &Scene) -> Result<Vec<NodeHeader<Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::node::Column::Table).await
}

#[test]
fn immutable_b_a_node_rows_kind_changed_around_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        ok(scene.writer.apply(begins(&scene, &first, GROUP, 1)?).await, "a node begins under the group kind")?;
        if !scene.findings(&scene.writer).await?.findings().is_empty() {
            return Err(String::from("a clean wall was given findings"));
        }
        let mut update = Query::update();
        let statement = update.table(store::node::Column::Table).value(store::node::Column::Kind, Expr::val(Cell::Text(String::from("forged")).value()));
        let touched = scene.around(statement).await?;
        let blocks = scene.blocks(&scene.writer).await?;
        let found = scene.findings(&scene.writer).await?;
        // The forge writes the node rows alone, so the commit of every block that wrote one is named and no other.
        let want: Vec<Finding<engine::refusal::Refusal>> = blocks.iter().map(|block| Finding::RowChanged { commit: block.sequence(), table: SealTable::Nodes }).collect();
        println!("[immutable_b] kind of {touched} node rows changed around the engine: findings {:?}", found.findings());
        if touched > 0 && found.findings() == want.as_slice() { Ok(()) } else { Err(format!("rows touched {touched}, findings {:?}, want {want:?}", found.findings())) }
    })
}

#[test]
fn deterministic_b_nodes_begun_under_a_kind_replay_to_the_same_rows_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let group = scene.version_of(GROUP, crate::scene::group(&scene.names)?)?;
        let account = scene.version_of(ACCOUNT, crate::scene::account(&scene.names)?)?;
        let first = account_of(&scene)?;
        let list = vec![scene.setup()?.into(), scene.moving(&group).await?, scene.moving(&account).await?, starts(&scene, &first)?, begins(&scene, &first, GROUP, 1)?];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        println!("[deterministic_b] replayed {ran} acts, {applied} applied, 0 differences");
        if ran != applied {
            return Err(format!("{applied} of {ran} acts applied"));
        }
        let other = Scene::bare().await?;
        let (group, account) = (other.version_of(GROUP, crate::scene::group(&other.names)?)?, other.version_of(ACCOUNT, crate::scene::account(&other.names)?)?);
        let first = account_of(&other)?;
        let list = vec![other.setup()?.into(), other.moving(&group).await?, other.moving(&account).await?, starts(&other, &first)?, begins(&other, &first, GROUP, 1)?];
        swapped_differs(&other, &list, 1, 4).await
    })
}

#[test]
fn ssot_b_a_nodes_kind_is_held_once_in_its_row_and_stated_as_no_fact() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        let command = begins(&scene, &first, GROUP, 1)?;
        ok(scene.writer.apply(command).await, "a node begins")?;
        let held: Vec<(String, i64)> = nodes(&scene).await?.iter().map(|row| (row.under().name().to_owned(), row.under().version())).collect();
        let facts: Vec<NodeFactRow<Read>> = rows(&scene.lane.walls, &scene.writer, store::node::FactColumn::Table).await?;
        let stated: BTreeSet<_> = facts.iter().map(|row| row.fact().attribute()).collect();
        println!("[ssot_b] node rows {held:?}; the nodes' facts name {} attributes", stated.len());
        if held.iter().any(|row| *row == (String::from(GROUP), 1)) && stated == BTreeSet::from([scene.names.node_state]) { Ok(()) } else { Err(format!("rows {held:?}, facts {stated:?}")) }
    })
}

#[test]
fn connected_b_a_node_begun_under_a_kind_the_wall_does_not_hold_is_refused_and_recorded() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        let done = refused(scene.writer.apply(begins(&scene, &first, "no such kind", 1)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "a node under a kind the wall never took")?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, done.transaction()).await?;
        println!("[connected_b] refused {} and recorded under trigger {trigger}", done.cause().code());
        Ok(())
    })
}

#[test]
fn correct_b_a_node_names_a_kind_and_version_in_force_and_no_node_of_no_kind_is_stored() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        ok(scene.writer.apply(begins(&scene, &first, GROUP, 1)?).await, "a node under the kind and version in force")?;
        denied(scene.writer.apply(begins(&scene, &first, "no such kind", 1)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "a kind the wall never took")?;
        denied(scene.writer.apply(begins(&scene, &first, GROUP, 2)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "a version above the one in force")?;
        if Under::of("a\0b", 1).is_ok() {
            return Err(String::from("a kind name no text column holds was made"));
        }
        // The check of gate 7 item 2: the act of the old correct_i2 begins a node with no kind. It cannot be written now: `Beginning::by`
        // takes the kind, and the program that leaves it out is refused by the compiler (compile_proof_b). What the store holds:
        let held = nodes(&scene).await?;
        let grouped = held.iter().filter(|row| row.under().name() == GROUP).count();
        println!("[correct_b] {} node rows, each with a kind; {grouped} under the group kind", held.len());
        if grouped == 1 { Ok(()) } else { Err(format!("{grouped} node rows under the group kind; wanted 1 (the three refused begins wrote none)")) }
    })
}

#[test]
fn enforced_b_the_nodes_kind_columns_are_not_null_and_a_row_of_no_kind_inserted_around_the_engine_is_refused_by_the_database() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        ok(scene.writer.apply(begins(&scene, &first, GROUP, 1)?).await, "a node begins")?;
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&scene.lane.url).await.map_err(shown)?;
        let nullable: Vec<(String, String)> = sqlx::query_as("select column_name::text, is_nullable::text from information_schema.columns where table_name = 'nodes' and column_name in ('kind', 'kind_version') order by column_name")
            .fetch_all(&pool)
            .await
            .map_err(shown)?;
        // A copy of the group node's row with the kind and the version absent: every other column is as a real row holds it.
        let columns: Vec<String> = sqlx::query_scalar("select column_name::text from information_schema.columns where table_name = 'nodes' order by ordinal_position").fetch_all(&pool).await.map_err(shown)?;
        let listed = columns.join(", ");
        let selected: Vec<String> = columns.iter().map(|name| if name == "kind" { String::from("null::text") } else if name == "kind_version" { String::from("null::bigint") } else if name == "id" { String::from("decode(md5(random()::text), 'hex')") } else { name.clone() }).collect();
        let forged = sqlx::query(&format!("insert into nodes ({listed}) select {} from nodes limit 1", selected.join(", "))).execute(&pool).await;
        pool.close().await;
        let refusal = match forged {
            Ok(done) => return Err(format!("a node row of no kind was inserted around the engine: {} row", done.rows_affected())),
            Err(failure) => failure,
        };
        let column = refusal.as_database_error().and_then(|database| database.try_downcast_ref::<sqlx::postgres::PgDatabaseError>()).and_then(|database| database.column().map(str::to_owned));
        let code = refusal.as_database_error().and_then(|database| database.code().map(|code| code.into_owned()));
        println!("[enforced_b] is_nullable {nullable:?}; an insert of a node of no kind: code {code:?}, column {column:?}");
        let both_not_null = nullable.len() == 2 && nullable.iter().all(|(_name, flag)| flag == "NO");
        if both_not_null && code.as_deref() == Some("23502") { Ok(()) } else { Err(format!("nullable {nullable:?}, code {code:?}, column {column:?}")) }
    })
}

#[test]
fn atomic_b_an_act_that_begins_two_nodes_whose_second_has_no_kind_in_force_writes_neither() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        let before = (grouped(&scene).await?, scene.held_starts().await?.len());
        let command = scene.world.command("begins two nodes", Vec::new())?;
        let ask = Ask::Fact { attribute: scene.names.node_state, value: FactValue::text("open").map_err(shown)? };
        let one = Beginning::by(scene.writer.wall(), command.transaction(), 0, &first, Under::of(GROUP, 1).map_err(shown)?).map_err(shown)?.stating(ask.clone());
        let two = Beginning::by(scene.writer.wall(), command.transaction(), 1, &first, Under::of("no such kind", 1).map_err(shown)?).map_err(shown)?.stating(ask);
        denied(scene.writer.apply(command.beginning(one).beginning(two)).await, Cause::Kind(Rule::UnitOfNoKindInForce), "the second node has no kind in force")?;
        let after = (grouped(&scene).await?, scene.held_starts().await?.len());
        println!("[atomic_b] group node rows (the refused act's own act node is the audit row, not counted) and start rows before {before:?}, after {after:?}");
        if before == after { Ok(()) } else { Err(String::from("a refused act left a row")) }
    })
}

#[test]
fn isolated_b_the_nodes_of_one_wall_are_read_by_no_other_and_a_wall_begins_nodes_under_its_own_kinds_only() -> Result<(), String> {
    run(async {
        let (one, two) = (Scene::new().await?, Scene::new().await?);
        one.five().await?;
        let first_one = started(&one).await?;
        let _account = two.hold(ACCOUNT, crate::scene::account(&two.names)?).await?;
        let first_two = started(&two).await?;
        ok(one.writer.apply(begins(&one, &first_one, GROUP, 1)?).await, "the first wall begins a node")?;
        let seen = grouped(&two).await?;
        denied(two.writer.apply(begins(&two, &first_two, GROUP, 1)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "the second wall took no group kind")?;
        println!("[isolated_b] nodes of the first wall read by the second: {seen}");
        if seen == 0 { Ok(()) } else { Err(String::from("another wall reads the node")) }
    })
}

#[test]
fn concurrent_b_four_valid_begins_and_one_without_a_kind_in_force_race_in_twenty_rounds_each_get_their_own_outcome() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        scene.five().await?;
        let (mut applied, mut denied_count) = (0_usize, 0_usize);
        for round in 0..20_usize {
            let barrier = Arc::new(Barrier::new(5));
            let mut callers = Vec::new();
            for caller in 0..5_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let first = started(&scene).await?;
                    let command = begins(&scene, &first, if caller == 4 { "no such kind" } else { GROUP }, 1)?;
                    let _wait = barrier.wait().await;
                    Ok::<_, String>((caller, scene.writer.apply(command).await))
                }));
            }
            for caller in callers {
                let (who, outcome) = caller.await.map_err(shown)??;
                match (who, outcome) {
                    (4, Ok(Outcome::Refused(done))) if done.cause() == Cause::Kind(Rule::UnitOfNoKindInForce) => denied_count = denied_count.saturating_add(1),
                    (4, other) => return Err(format!("round {round}: the begin under no kind in force got {other:?}")),
                    (_valid, Ok(Outcome::Applied(_))) => applied = applied.saturating_add(1),
                    (_valid, other) => return Err(format!("round {round}: a valid begin got {other:?}")),
                }
            }
        }
        let held = nodes(&scene).await?.iter().filter(|row| row.under().name() == GROUP).count();
        println!("[concurrent_b] 20 rounds of 5 callers: {applied} applied, {denied_count} refused with the node state unreadable (no kind in force to read it under), {held} group node rows");
        if applied == 80 && denied_count == 20 && held == 80 { Ok(()) } else { Err(format!("{applied} applied, {denied_count} refused, {held} rows")) }
    })
}

#[test]
fn audited_b_a_refused_begin_names_its_agent_and_its_code() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let first = started(&scene).await?;
        let done = refused(scene.writer.apply(begins(&scene, &first, "no such kind", 1)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "no kind in force")?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, done.transaction()).await?;
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| String::from("the refusal names no trigger"))?;
        if named.agent() == scene.world.agent { Ok(()) } else { Err(String::from("the refusal names another agent than the one that proved it")) }
    })
}

#[test]
fn load_b_four_thousand_nodes_begun_under_a_kind_by_eight_callers() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        scene.five().await?;
        const PER_ACT: usize = 50;
        const ACTS: usize = 80;
        let load_before = std::fs::read_to_string("/proc/loadavg").map_err(shown)?;
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let first = started(&scene).await?;
                    let mut command = scene.world.command("begins nodes", Vec::new())?;
                    let ask = Ask::Fact { attribute: scene.names.node_state, value: FactValue::text("open").map_err(shown)? };
                    for position in 0..PER_ACT {
                        let node = Beginning::by(scene.writer.wall(), command.transaction(), position, &first, Under::of(GROUP, 1).map_err(shown)?).map_err(shown)?.stating(ask.clone());
                        command = command.beginning(node);
                    }
                    let at = Instant::now();
                    ok(scene.writer.apply(command).await, "an act of nodes")?;
                    times.push(at.elapsed().as_micros());
                    each = each.saturating_add(8);
                }
                Ok::<_, String>(times)
            }));
        }
        let mut times = Vec::new();
        for caller in callers {
            times.extend(caller.await.map_err(shown)??);
        }
        let ms = began.elapsed().as_millis();
        let total = PER_ACT.saturating_mul(ACTS);
        let (p99, per_second) = (p99(&mut times)?, per_second(total, ms)?);
        let load_after = std::fs::read_to_string("/proc/loadavg").map_err(shown)?;
        let held = nodes(&scene).await?.iter().filter(|row| row.under().name() == GROUP).count();
        println!("[load_b] {total} nodes in {ACTS} acts of {PER_ACT} by 8 callers: {ms} ms, {per_second} nodes a second, p99 of an act {} ms", p99 / 1000);
        println!("[load_b] host load average before {}, after {}; local figure only, not the cell-limit run; {held} group node rows", load_before.trim(), load_after.trim());
        if held == total { Ok(()) } else { Err(format!("{held} node rows of {total}")) }
    })
}
