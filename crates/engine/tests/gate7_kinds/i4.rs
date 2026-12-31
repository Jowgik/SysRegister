//! Item 4: the writer runs each kind's own checks on every act, through one door (`Held::checks`), for every unit the act starts or
//! changes (design.md section 6, step 5; founder-rulings.md#the-test: "kinds must be enforced by the writer").

use unit::records::Stateful;
use crate::common::{applied, denied, ok, refused, run, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{CALL, GROUP, LISTING, Scene, account, guarded, listing, number, text};
use action::operation::Operation as Primitive;
use base::fact::FactValue;
use engine::cause::Cause;
use engine::command::Starting;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use operators::refusal::Refusal as OperatorRefusal;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use tokio::sync::Barrier;
use node::link::Beginning;
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::transactions::{Effect, Transaction};
use unit::shelf::Shelf;
use fixture::carry::Project;

fn kind(refusal: KindRefusal) -> Cause {
    Cause::Kind(Rule::Unit(refusal))
}

const LESS: KindRefusal = KindRefusal::Operator(OperatorRefusal::MustBeLess);

/// A listing kind whose price may equal the asking: the rule is "less than or equal".
fn loose(scene: &Scene) -> Result<Entity, Failure> {
    let below_or_at = operators::rule::Rule::declared(
        operators::rule::Operand::Fact { holder: operators::rule::Holder::Unit, attribute: scene.names.price, fact_type: base::fact::FactType::Number },
        operators::rule::Operator::LessThanOrEqual,
        operators::rule::Operand::Fact { holder: operators::rule::Holder::Unit, attribute: scene.names.asking, fact_type: base::fact::FactType::Number },
    )?;
    Ok(Entity::new(scene.names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "sold"))
        .and_then(|entity| entity.with(scene.names.price, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(scene.names.asking, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(below_or_at))?)
}

/// The source text of a file of the engine crate.
fn source(path: &str) -> Result<String, Failure> {
    let file = std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")));
    std::fs::read_to_string(&file).map_err(|why| Failure::file(&file, why))
}

/// The source text of a file of the engine crate that is split by duty: the index, then every file of the folder of its name
/// and of the folders in it.
fn split(path: &str) -> Result<String, Failure> {
    let mut text = source(&format!("{path}.rs"))?;
    let mut folders = vec![std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|why| Failure::file(&folder, why))? {
            let found = entry.map_err(|why| Failure::file(&folder, why))?.path();
            if found.is_dir() {
                folders.push(found);
            } else {
                text.push_str(&std::fs::read_to_string(&found).map_err(|why| Failure::file(&found, why))?);
            }
        }
    }
    Ok(text)
}

#[test]
fn immutable_i4_a_refused_check_leaves_the_units_version_chain_and_a_forged_fact_that_breaks_the_rule_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let start = scene.listed(5, 10)?;
        let done = applied(scene.writer.apply(scene.starts(&start)?).await, "a listing starts")?;
        let before = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(scene.changing(start.unit(), vec![number(scene.names.price, 10)])?).await, &kind(LESS), "a price raised to the asking")?;
        let after = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        if before.versions != after.versions || before.facts != after.facts || scene.findings(&scene.writer).await? != 0 {
            return Err(Failure::unequal("the version rows, the fact rows and the findings of the wall after a refused check", &(before.versions, before.facts, 0), &(after.versions, after.facts, scene.findings(&scene.writer).await?)));
        }
        let touched = scene.forge_act_fact(&scene.writer, scene.names.price).await?;
        support::say!("[immutable_i4] a refused check left the unit's {} version rows and {} fact rows as they were; no action fact row holds the price attribute: {touched} touched", after.versions.len(), after.facts.len());
        let mut update = sea_query::Query::update();
        let statement = update
            .table(store::record::fact::FactColumn::Table)
            .value(store::record::fact::FactColumn::Value, sea_query::Expr::val(store::stored::Cell::Bytes(99_i64.to_be_bytes().to_vec()).value()))
            .and_where(sea_query::ExprTrait::eq(sea_query::Expr::col(store::record::fact::FactColumn::Attribute), sea_query::Expr::val(store::stored::Cell::Id(scene.names.price).value())));
        let forged = scene.around(statement).await?;
        let commit = scene.commit_of(&scene.writer, done.transaction()).await?;
        let found = scene.report(&scene.writer).await?;
        let want = [Finding::RowChanged { commit, table: SealTable::UnitVersions }];
        support::say!("[immutable_i4] the price of the unit changed around the engine to 99, past its asking: {forged} row, findings {:?}", found.findings());
        if forged == 1 && found.findings() == want { Ok(()) } else { Err(Failure::unequal("the rows forged and the findings", &(1_i32, &want), &(forged, found.findings()))) }
    })
}

#[test]
fn deterministic_i4_applied_and_refused_checks_replay_with_the_same_causes_and_a_swapped_order_differs() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let version = scene.version_of(LISTING, listing(&scene.names)?)?;
        scene.declare(&version).await?;
        let good = scene.listed(5, 10)?;
        let list = vec![
            scene.setup()?.into(),
            scene.moving(&version)?,
            scene.starts(&good)?,
            scene.starts(&scene.listed(10, 10)?)?,
            scene.starts(&crate::scene::started(&scene.listing_one()?)?.stating(text(scene.names.state, "sold")?).stating(number(scene.names.price, 1)).stating(number(scene.names.asking, 2)))?,
            scene.starts(&scene.listed(5, 10)?.stating(number(scene.names.stray, 1)))?,
            scene.changing(good.unit(), vec![number(scene.names.price, 10)])?,
            scene.stepping(good.unit(), "sold")?,
        ];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        support::say!("[deterministic_i4] replayed {ran} acts, {applied} applied and {} refused by a kind's check, 0 differences in outcomes and rows", ran.checked_sub(applied).ok_or_else(|| Failure::overflow("the count of acts refused"))?);
        if applied != 5 || ran != 9 {
            // The founding, the declaration, the move, the good start and the step apply; four starts and changes break their kind.
            return Err(Failure::unequal("the acts applied and the acts run", &(5, 9), &(applied, ran)));
        }
        let other = Scene::bare().await?;
        let version = other.version_of(LISTING, listing(&other.names)?)?;
        other.declare(&version).await?;
        let list = vec![other.setup()?.into(), other.moving(&version)?, other.starts(&other.listed(5, 10)?)?];
        swapped_differs(&other, &list, 1, 2).await
    })
}

#[test]
fn ssot_i4_a_unit_is_judged_by_the_one_version_its_wall_holds_whichever_version_its_pin_names() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (shelf, first) = Shelf::<Entity>::of(scene.pwriter.wall()).declared(LISTING, listing(&scene.names)?)?;
        let second = shelf.declared(LISTING, loose(&scene)?)?.1;
        scene.declare(&first).await?;
        scene.declare(&second).await?;
        scene.take(&first).await?;
        let old = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&old)?).await, "a listing under version 1")?;
        let at = |version: &unit::shelf::Version<Entity>| -> Result<Starting, Failure> { Ok(crate::scene::started(version)?.stating(text(scene.names.state, "open")?).stating(number(scene.names.price, 10)).stating(number(scene.names.asking, 10))) };
        denied(scene.writer.apply(scene.starts(&at(&first)?)?).await, &kind(LESS), "price equal to asking under version 1, the version in force")?;
        scene.take(&second).await?;
        ok(scene.writer.apply(scene.starts(&at(&first)?)?).await, "price equal to asking, a pin to version 1, judged by version 2 which the wall holds")?;
        ok(scene.writer.apply(scene.changing(old.unit(), vec![number(scene.names.price, 10)])?).await, "the old unit, judged by version 2 (design.md 4.7: every unit is on the version its wall holds)")
    })
}

#[test]
fn connected_i4_every_unit_an_act_changes_is_judged_by_its_own_kind_and_one_failing_refuses_the_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let (listed, named) = (scene.listed(5, 10)?, crate::scene::started(&scene.account_one()?)?.stating(text(scene.names.state, "active")?));
        for starting in [&listed, &named] {
            ok(scene.writer.apply(scene.starts(starting)?).await, "a unit starts")?;
        }
        let both = |price: i64, stray_on: engine::command::Changing| -> Result<engine::command::Command, Failure> {
            Ok(scene.world.command("changes two units", Vec::new())?.changing(engine::command::Changing::new(listed.unit()).stating(number(scene.names.price, price))).changing(stray_on))
        };
        let account_stray = engine::command::Changing::new(named.unit()).stating(number(scene.names.stray, 1));
        let account_ok = engine::command::Changing::new(named.unit()).stating(text(scene.names.account, "a name")?);
        denied(scene.writer.apply(both(6, account_stray)?).await, &kind(KindRefusal::AttributeNotInKind), "the account breaks its kind")?;
        denied(scene.writer.apply(both(10, engine::command::Changing::new(named.unit()).stating(text(scene.names.account, "a name")?))?).await, &kind(LESS), "the listing breaks its kind")?;
        ok(scene.writer.apply(both(6, account_ok)?).await, "both units meet their kinds")
    })
}

#[test]
fn correct_i4_each_check_a_kind_owns_has_its_good_case_beside_its_refusal() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let _late = scene.hold("late", guarded(&scene.names, 86_400_000_000)?).await?;
        let start = |state: &str, price: i64, asking: i64| -> Result<engine::command::Command, Failure> {
            scene.starts(&crate::scene::started(&scene.listing_one()?)?.stating(text(scene.names.state, state)?).stating(number(scene.names.price, price)).stating(number(scene.names.asking, asking)))
        };
        ok(scene.writer.apply(start("open", 5, 10)?).await, "the first state, a price below the asking")?;
        denied(scene.writer.apply(start("sold", 5, 10)?).await, &kind(KindRefusal::StartStateWrong), "a start in a later state")?;
        denied(scene.writer.apply(start("open", 10, 10)?).await, &kind(LESS), "a price at the asking")?;
        denied(scene.writer.apply(start("open", 11, 10)?).await, &kind(LESS), "a price above the asking")?;
        let stray = scene.starts(&scene.listed(5, 10)?.stating(number(scene.names.stray, 1)))?;
        denied(scene.writer.apply(stray).await, &kind(KindRefusal::AttributeNotInKind), "a fact the kind does not describe")?;
        let first = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&first)?).await, "a listing")?;
        ok(scene.writer.apply(scene.stepping(first.unit(), "sold")?).await, "open to sold, a step the kind names")?;
        denied(scene.writer.apply(scene.stepping(first.unit(), "open")?).await, &Cause::Kind(Rule::StateStepNotAllowed), "sold to open, a step it does not name")?;
        let agent = scene.starts(&crate::scene::started(&scene.account_one()?)?.stating(text(scene.names.state, "active")?).stating(text(scene.names.account, "a name")?))?;
        ok(scene.writer.apply(agent).await, "an agent states a fact its kind describes")?;
        denied(scene.writer.apply(scene.starts(&crate::scene::started(&scene.account_one()?)?.stating(text(scene.names.state, "active")?).stating(number(scene.names.stray, 1)))?).await, &kind(KindRefusal::AttributeNotInKind), "an agent states a fact its kind does not describe")?;
        // A call hands only its arguments: the writer makes the agent and its group from the operation's steps.
        let call = |name: &str| -> Result<engine::command::Command, Failure> {
            Ok(scene.world.command("calls the kind", Vec::new())?.calling(name, 1, Primitive::Start, &[("node", FactValue::text("open")?)])?)
        };
        ok(scene.writer.apply(call(CALL)?).await, "a call before its guard's time")?;
        denied(scene.writer.apply(call("late")?).await, &kind(LESS), "a call after its guard's time")?;
        // A transaction kind states which effects its transactions may have, and the writer holds each act to it: the node begin
        // whose parts need a fact and a membership is refused JG1231 under a kind that allows facts alone, beside an act of an
        // allowed effect applied.
        let _facts = scene.hold("facts only", Transaction::allowing(&[Effect::Fact], &[])?).await?;
        let allowed = scene.starts(&scene.listed(5, 10)?)?.transaction_under("facts only", 1)?;
        ok(scene.writer.apply(allowed).await, "a listing starts under a kind whose effects allow it")?;
        let member = crate::scene::started(&scene.account_one()?)?.stating(text(scene.names.state, "active")?);
        let starts_member = scene.starts(&member)?.transaction_under("facts only", 1)?;
        ok(scene.writer.apply(starts_member).await, "an account starts under a kind whose effects allow it")?;
        let command = scene.world.command("begins a node", Vec::new())?;
        let node = Beginning::by(scene.writer.wall(), command.transaction(), 0, &member, record::start::Under::of(GROUP, 1)?)?
            .stating(node::fact::Ask::Fact { attribute: scene.names.node_state, value: FactValue::text("open")? });
        let begun = command.beginning(node).transaction_under("facts only", 1)?;
        denied(scene.writer.apply(begun).await, &Cause::Kind(Rule::Unit(KindRefusal::EffectNotAllowed)), "a node begun under a transaction kind that allows facts alone")?;
        if scene.findings(&scene.writer).await? != 0 {
            return Err(Failure::standing("findings of the seal after a refused node begin", scene.report(&scene.writer).await?.findings()));
        }
        Ok(())
    })
}

#[test]
fn enforced_i4_the_checks_of_every_kind_run_through_one_door_and_each_refusal_has_its_own_code() -> Result<(), Failure> {
    let judge = [split("src/kind_rules/judge")?, split("src/kind_rules/act_plan")?].concat();
    let outside = [".judged(", ".admits(", ".guarded(", ".begins(", ".describes("];
    let direct: Vec<(&str, usize)> = outside.iter().map(|call| (*call, judge.matches(call).count())).filter(|(_call, count)| *count > 0).collect();
    let codes: Vec<&str> = [kind(KindRefusal::StartStateWrong), kind(KindRefusal::AttributeNotInKind), kind(LESS), Cause::Kind(Rule::StateStepNotAllowed)].iter().map(Cause::code).collect();
    support::say!("[enforced_i4] codes {codes:?}; calls into a kind's own checks from the judge and the plan, outside Held::checks: {direct:?}");
    let distinct: std::collections::BTreeSet<&str> = codes.iter().copied().collect();
    if distinct.len() != codes.len() {
        return Err(Failure::unequal("the codes of the checks, each its own", &distinct, &codes));
    }
    // The membership kind's count rules and node rules run in `nodes`, beside the door.
    if direct.is_empty() { Ok(()) } else { Err(Failure::standing("calls by which the judge reaches a kind's own checks outside Held::checks, each with its count", &direct)) }
}

#[test]
fn atomic_i4_an_act_of_two_starts_whose_second_breaks_its_kind_writes_neither() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let before = (scene.held_starts().await?.len(), scene.fact_rows(&scene.writer).await?.len());
        let command = scene.world.command("starts two units", Vec::new())?.starting(scene.listed(5, 10)?).starting(scene.listed(10, 10)?);
        denied(scene.writer.apply(command).await, &kind(LESS), "the second price is at the asking")?;
        let after = (scene.held_starts().await?.len(), scene.fact_rows(&scene.writer).await?.len());
        support::say!("[atomic_i4] start rows and action fact rows before {before:?}, after {after:?}");
        if before == after { Ok(()) } else { Err(Failure::unequal("the start rows and action fact rows after a refused act", &before, &after)) }
    })
}

#[test]
fn isolated_i4_each_wall_is_judged_by_the_version_of_the_kind_it_took() -> Result<(), Failure> {
    run(async {
        let (strict, lax) = (Scene::new().await?, Scene::new().await?);
        let _held = strict.hold(LISTING, listing(&strict.names)?).await?;
        let _other = lax.hold(LISTING, loose(&lax)?).await?;
        denied(strict.writer.apply(strict.starts(&strict.listed(10, 10)?)?).await, &kind(LESS), "the strict wall, a price at the asking")?;
        ok(lax.writer.apply(lax.starts(&lax.listed(10, 10)?)?).await, "the lax wall, the same price")
    })
}

#[test]
fn concurrent_i4_two_valid_and_two_breaking_starts_race_in_twenty_rounds_each_get_one_outcome() -> Result<(), Failure> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let _five = scene.five().await?;
        let (mut good, mut bad) = (0_usize, 0_usize);
        for round in 0..20_usize {
            let barrier = Arc::new(Barrier::new(4));
            let mut callers = Vec::new();
            for caller in 0..4_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let command = scene.starts(&scene.listed(if caller < 2 { 5 } else { 10 }, 10)?)?;
                    let _wait = barrier.wait().await;
                    Ok::<_, Failure>((caller, scene.writer.apply(command).await))
                }));
            }
            for caller in callers {
                let (who, outcome) = caller.await??;
                match (who < 2, outcome) {
                    (true, Ok(Outcome::Applied(_))) => good = good.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?,
                    (false, Ok(Outcome::Refused(done))) if done.cause() == kind(LESS) => bad = bad.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?,
                    (false, Ok(Outcome::Repeated(done))) if done.cause() == kind(LESS) => bad = bad.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?,
                    (_valid, other) => return Err(Failure::unequal("the outcome of a caller: applied for the first two, refused for the others", &(if who < 2 { Ok("Applied") } else { Err(kind(LESS)) }), &other).within(&(round, who))),
                }
            }
        }
        let units = scene.held_starts().await?.iter().filter(|row| row.under().name() == LISTING).count();
        support::say!("[concurrent_i4] 20 rounds of 4 callers: {good} applied, {bad} refused with {}, {units} listing start rows", kind(LESS).code());
        if good == 40 && bad == 40 && units == 40 { Ok(()) } else { Err(Failure::unequal("the starts applied, the starts refused and the listing start rows", &(40_i32, 40_i32, 40_i32), &(good, bad, units))) }
    })
}

#[test]
fn audited_i4_a_refusal_by_a_kinds_check_names_its_agent_its_code_and_its_reason() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let done = refused(scene.writer.apply(scene.starts(&scene.listed(10, 10)?)?).await, &kind(LESS), "a price at the asking")?;
        let applied_one = applied(scene.writer.apply(scene.starts(&scene.listed(5, 10)?)?).await, "a good start")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or_else(|| Failure::missing("transaction row of the refusal", &headers))?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause),
            transaction::outcome::Outcome::Applied => None,
        };
        support::say!("[audited_i4] the refusal is a transaction row with its reason {:?} and cause {:?}", header.reason(), recorded.clone().map(|cause| cause.code()));
        for tx in [done.transaction(), applied_one.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.writer).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger of the act", &trigger))?;
            if named.agent() != scene.world.agent {
                return Err(Failure::unequal("the agent the act names, the one that proved it", &scene.world.agent, &named.agent()).within(&tx));
            }
        }
        if recorded == Some(kind(LESS)) { Ok(()) } else { Err(Failure::unrefused(&kind(LESS), &recorded).within("the recorded cause, the kind's own")) }
    })
}

#[test]
fn load_i4_four_thousand_single_unit_acts_each_judged_by_a_kind_rule_by_eight_callers() -> Result<(), Failure> {
    run(async {
        const ACTS: usize = 4_000;
        let scene = Arc::new(Scene::new().await?);
        let _five = scene.five().await?;
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let command = scene.starts(&scene.listed(5, 10)?)?;
                    let at = Instant::now();
                    ok(scene.writer.apply(command).await, "a start")?;
                    times.push(at.elapsed().as_micros());
                    each = each.checked_add(8).ok_or_else(|| Failure::overflow("a count of the check"))?;
                }
                Ok::<_, Failure>(times)
            }));
        }
        let mut times = Vec::new();
        for caller in callers {
            times.extend(caller.await??);
        }
        let ms = began.elapsed().as_millis();
        let p99 = crate::scene::p99(&mut times)?;
        let per_second = crate::scene::per_second(ACTS, ms)?;
        support::say!("[load_i4] {ACTS} acts, each judged by the entity kind's rule, by 8 callers: {ms} ms, {per_second} acts a second, p99 {} ms (the cell's floor: 500 a second, p99 50 ms)", p99 / 1000);
        crate::scene::meets_floor("load_i4", per_second, p99)?;
        support::say!("[load_i4] local figure only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        Ok(())
    })
}

#[test]
fn private_i4_a_rule_a_kind_runs_over_a_fact_it_marks_sensitive_runs_over_ciphertext() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let stored = crate::scene::sensitive_as_stored(&scene).await?;
        support::say!("[private_i4] the fact a kind's checks read and the kind marks Sensitive is stored as the plain text: {}", stored == b"secret name");
        let _unused = account(&scene.names)?;
        // No ciphertext, against design.md section 10.
        if stored == b"secret name" { Err(Failure::standing("facts a kind marks Sensitive that the writer's kind checks read from plain text", &["secret name"])) } else { Ok(()) }
    })
}
