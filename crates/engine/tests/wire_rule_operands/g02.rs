//! G02: a holding. A credit unit, once active, holds at most its limit.

use crate::bars::{self, Item, Made, Mixed};
use crate::common::run;
use crate::scene::{Scene, amount, text};
use engine::cause::Cause;
use engine::command::Command;
use engine::kind_rules::refusal::Rule;
use operators::refusal::Refusal as OperatorRefusal;
use support::failure::Failure;
use unit::refusal::Refusal as KindRefusal;

fn cause(refusal: OperatorRefusal) -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::Operator(refusal)))
}

struct Credit;

impl Item for Credit {
    const NAME: &'static str = "g02";
    const KIND: &'static str = "credit";
    const UPGRADES: &'static str = "credit";

    async fn good(scene: &Scene) -> Result<Made, Failure> {
        let unit = scene.lent(100, 80).await?;
        Ok(Made { command: scene.activates(unit)?, unit, agent: scene.world.agent })
    }

    async fn bad(scene: &Scene) -> Result<(Made, Cause), Failure> {
        let unit = scene.lent(100, 150).await?;
        Ok((Made { command: scene.activates(unit)?, unit, agent: scene.world.agent }, cause(OperatorRefusal::MustImply)))
    }

    async fn mixed(scene: &Scene) -> Result<Mixed, Failure> {
        let (within, over) = (scene.lent(100, 80).await?, scene.lent(100, 150).await?);
        let both = scene.world.command("activates two", Vec::new())?.changing(engine::command::Changing::new(within).stating(text(scene.names.state, "active")?)).changing(engine::command::Changing::new(over).stating(text(scene.names.state, "active")?));
        Ok(Mixed { command: both, cause: cause(OperatorRefusal::MustImply), untouched: vec![within, over], good_alone: scene.activates(within)? })
    }

    fn racers(_scene: &Scene) -> impl Future<Output = Result<Option<(Command, Command, Cause)>, Failure>> {
        std::future::ready(Ok(None))
    }
}

#[test]
fn immutable_g02_a_refused_activation_writes_nothing_and_a_forged_fact_is_named_by_the_seal() -> Result<(), Failure> {
    run(bars::immutable::<Credit>())
}

#[test]
fn deterministic_g02_a_writer_opened_from_the_record_rebuilds_the_holdings_and_answers_as_the_first_did() -> Result<(), Failure> {
    run(bars::deterministic::<Credit>())
}

#[test]
fn deterministic_g02_a_replay_on_a_second_database_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(bars::replay::<Credit>())
}

#[test]
fn ssot_g02_the_rule_is_one_declaration_and_a_move_to_version_two_touches_no_unit_row() -> Result<(), Failure> {
    run(bars::ssot::<Credit>())
}

#[test]
fn connected_g02_the_unit_holds_the_kind_whose_rule_judges_it() -> Result<(), Failure> {
    run(bars::connected::<Credit>())
}

#[test]
fn enforced_g02_a_refused_activation_writes_no_unit_and_a_foreign_act_is_unproven() -> Result<(), Failure> {
    run(bars::enforced::<Credit>())
}

#[test]
fn atomic_g02_one_unit_within_its_limit_beside_one_over_it_leaves_neither() -> Result<(), Failure> {
    run(bars::atomic::<Credit>())
}

#[test]
fn isolated_g02_activations_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(bars::isolated::<Credit>())
}

#[test]
fn concurrent_g02_a_good_and_a_bad_activation_race_in_twenty_rounds_one_outcome_each() -> Result<(), Failure> {
    run(bars::concurrent::<Credit>())
}

#[test]
fn audited_g02_each_activation_is_recorded_with_its_cause_its_reason_and_its_agent() -> Result<(), Failure> {
    run(bars::audited::<Credit>())
}

#[test]
fn correct_g02_the_holding_after_the_act_is_read_and_a_missing_holding_is_never_a_zero() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let unfunded = scene.lent(100, 0).await?;
        scene.refuses(scene.activates(unfunded)?, &cause(OperatorRefusal::HoldingMissing), "an unfunded unit is not read as holding zero").await?;
        let exact = scene.lent(100, 100).await?;
        scene.applies(scene.activates(exact)?, "a holding equal to the limit").await?;
        let over = scene.lent(100, 101).await?;
        scene.refuses(scene.activates(over)?, &cause(OperatorRefusal::MustImply), "a holding above the limit").await?;
        scene.refuses(scene.maker_states(exact, amount(scene.names.limit, 50)?)?, &cause(OperatorRefusal::MustImply), "the limit lowered below what the active unit holds").await?;
        scene.applies(scene.maker_states(exact, amount(scene.names.limit, 500)?)?, "the limit raised").await?;
        support::say!("correct: g02: missing holding {}, at the limit applied, above it {}, limit lowered below the holding {}", OperatorRefusal::HoldingMissing.code(), OperatorRefusal::MustImply.code(), OperatorRefusal::MustImply.code());
        Ok(())
    })
}

#[test]
fn load_g02_one_thousand_credit_units_activated_and_two_hundred_refused_run_locally() -> Result<(), Failure> {
    run(async {
        const UNITS: usize = 1_000;
        const REFUSED: usize = 200;
        let scene = Scene::new().await?;
        let mut within = Vec::new();
        for _each in 0..UNITS {
            within.push(scene.lent(100, 80).await?);
        }
        let mut over = Vec::new();
        for _each in 0..REFUSED {
            over.push(scene.lent(100, 150).await?);
        }
        support::say!("load: g02: host load average {}", std::fs::read_to_string("/proc/loadavg")?.trim());
        let began = std::time::Instant::now();
        for chunk in within.chunks(100) {
            let mut command = scene.world.command("activates", Vec::new())?;
            for unit in chunk {
                command = command.changing(engine::command::Changing::new(*unit).stating(text(scene.names.state, "active")?));
            }
            scene.applies(command, "an act of activations").await?;
        }
        let ms = began.elapsed().as_millis().max(1);
        support::say!("load: g02: {UNITS} activations judged by a holding in {} acts: {ms} ms, {} a second; host load average {}", UNITS / 100, u128::try_from(UNITS)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the acts a second"))?, std::fs::read_to_string("/proc/loadavg")?.trim());
        let began = std::time::Instant::now();
        for unit in &over {
            scene.refuses(scene.activates(*unit)?, &cause(OperatorRefusal::MustImply), "a refused activation").await?;
        }
        let ms = began.elapsed().as_millis().max(1);
        support::say!("load: g02: {REFUSED} refused activations one act each: {ms} ms, {} a second; host load average {}", u128::try_from(REFUSED)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the acts a second"))?, std::fs::read_to_string("/proc/loadavg")?.trim());
        crate::common::writes_floor(REFUSED, ms)?;
        Ok(())
    })
}
