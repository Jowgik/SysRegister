//! G16: two agents differ. The maker (the first agent) asserts the request; the checker (a second agent) approves it.

use crate::bars::{self, Item, Made, Mixed};
use crate::common::{denied, run};
use crate::scene::{Scene, text};
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, Command, Starting};
use engine::kind_rules::refusal::Rule;
use operators::refusal::Refusal as OperatorRefusal;
use support::failure::Failure;
use unit::refusal::Refusal as KindRefusal;

fn cause(refusal: OperatorRefusal) -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::Operator(refusal)))
}

struct Approval;

impl Item for Approval {
    const NAME: &'static str = "g16";
    const KIND: &'static str = "approval";
    const UPGRADES: &'static str = "approval";

    async fn good(scene: &Scene) -> Result<Made, Failure> {
        let unit = scene.requested("buy").await?;
        Ok(Made { command: scene.checker_states(unit, text(scene.names.approval, "yes")?)?, unit, agent: scene.checker.unit.unit() })
    }

    async fn bad(scene: &Scene) -> Result<(Made, Cause), Failure> {
        let unit = scene.requested("buy").await?;
        Ok((Made { command: scene.maker_states(unit, text(scene.names.approval, "yes")?)?, unit, agent: scene.world.agent }, cause(OperatorRefusal::MustImply)))
    }

    async fn mixed(scene: &Scene) -> Result<Mixed, Failure> {
        let (first, second) = (scene.requested("buy").await?, scene.requested("buy").await?);
        scene.applies(scene.checker_states(second, text(scene.names.request, "buy again")?)?, "the checker restates the second request").await?;
        let approve = |units: &[Uuid]| -> Result<Command, Failure> {
            let mut command = scene.checker.command(&scene.world, "the checker approves")?;
            for unit in units {
                command = command.changing(Changing::new(*unit).stating(text(scene.names.approval, "yes")?));
            }
            Ok(command)
        };
        Ok(Mixed { command: approve(&[first, second])?, cause: cause(OperatorRefusal::MustImply), untouched: vec![first, second], good_alone: approve(&[first])? })
    }

    fn racers(_scene: &Scene) -> impl Future<Output = Result<Option<(Command, Command, Cause)>, Failure>> {
        std::future::ready(Ok(None))
    }
}

#[test]
fn immutable_g16_a_refused_approval_writes_nothing_and_a_forged_fact_is_named_by_the_seal() -> Result<(), Failure> {
    run(bars::immutable::<Approval>())
}

#[test]
fn deterministic_g16_a_writer_opened_from_the_record_answers_as_the_first_did() -> Result<(), Failure> {
    run(bars::deterministic::<Approval>())
}

#[test]
fn deterministic_g16_a_replay_on_a_second_database_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(bars::replay::<Approval>())
}

#[test]
fn ssot_g16_the_rule_is_one_declaration_and_a_move_to_version_two_touches_no_unit_row() -> Result<(), Failure> {
    run(bars::ssot::<Approval>())
}

#[test]
fn connected_g16_the_unit_holds_the_kind_whose_rule_judges_it() -> Result<(), Failure> {
    run(bars::connected::<Approval>())
}

#[test]
fn enforced_g16_a_refused_approval_writes_no_unit_and_a_foreign_act_is_unproven() -> Result<(), Failure> {
    run(bars::enforced::<Approval>())
}

#[test]
fn atomic_g16_one_unit_the_checker_may_approve_beside_one_it_may_not_leaves_neither() -> Result<(), Failure> {
    run(bars::atomic::<Approval>())
}

#[test]
fn isolated_g16_approvals_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(bars::isolated::<Approval>())
}

#[test]
fn concurrent_g16_the_maker_and_the_checker_approve_at_once_in_twenty_rounds_one_outcome_each() -> Result<(), Failure> {
    run(bars::concurrent::<Approval>())
}

#[test]
fn audited_g16_each_approval_is_recorded_with_its_cause_its_reason_and_the_agent_that_signed_it() -> Result<(), Failure> {
    run(bars::audited::<Approval>())
}

#[test]
fn correct_g16_the_agent_who_asserted_the_request_cannot_approve_it_and_another_agent_can() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let unit = scene.requested("buy").await?;
        scene.refuses(scene.maker_states(unit, text(scene.names.approval, "yes")?)?, &cause(OperatorRefusal::MustImply), "the maker approves its own request").await?;
        scene.applies(scene.maker_states(unit, text(scene.names.request, "buy more")?)?, "the maker edits its request, no approval stated, so the rule does not apply").await?;
        scene.applies(scene.checker_states(unit, text(scene.names.approval, "yes")?)?, "the checker approves").await?;
        support::say!("correct: g16: maker refused {}, checker applied, maker's later edit applied", OperatorRefusal::MustImply.code());
        let other = scene.requested("buy").await?;
        scene.applies(scene.checker_states(other, text(scene.names.request, "buy again")?)?, "the checker restates the request").await?;
        scene.refuses(scene.checker_states(other, text(scene.names.approval, "yes")?)?, &cause(OperatorRefusal::MustImply), "the checker approves a request it last asserted").await?;
        scene.applies(scene.maker_states(other, text(scene.names.request, "buy back")?)?, "the maker restates the request").await?;
        scene.applies(scene.checker_states(other, text(scene.names.approval, "yes")?)?, "the checker approves what the maker last asserted").await?;
        let start = Starting::of_version(&crate::scene::kind_of(&scene.names, "approval", 1)?)?
            .stating(text(scene.names.state, "open")?)
            .stating(text(scene.names.request, "buy")?)
            .stating(text(scene.names.approval, "yes")?);
        denied(scene.send(scene.world.starts(&start)?).await, &cause(OperatorRefusal::NoEarlierAct), "a start stating request and approval has no earlier act")?;
        support::say!("correct: g16: a start stating request and approval is refused {}", OperatorRefusal::NoEarlierAct.code());
        Ok(())
    })
}

#[test]
fn compile_proof_g16_g02_each_program_of_the_wiring_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    crate::proof::run_programs("wiring", &[
        "own/acting-built-with-its-fields.rs",
        "own/told-built-with-its-fields.rs",
        "own/standing-without-agent-of.rs",
        "own/standing-whole-compiles.rs",
        "own/plan-signed-compiles.rs",
    ])
}

#[test]
fn load_g16_two_thousand_approvals_by_a_checker_and_two_hundred_refused_ones_run_locally() -> Result<(), Failure> {
    run(async {
        const UNITS: usize = 2_000;
        const REFUSED: usize = 200;
        let scene = Scene::new().await?;
        let mut units = Vec::new();
        for _each in 0..(UNITS / 100) {
            let mut starts = scene.world.command("starts requests", Vec::new())?;
            let mut joins = scene.world.command("joins the pool", Vec::new())?;
            for _unit in 0_i32..100_i32 {
                let start = Starting::of_version(&crate::scene::kind_of(&scene.names, "approval", 1)?)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.request, "buy")?);
                units.push(start.unit());
                joins = joins.joining(&start, &scene.pool);
                starts = starts.starting(start);
            }
            scene.applies(starts, "an act of starts").await?;
            scene.applies(joins, "an act of joins").await?;
        }
        support::say!("load: g16: host load average {}", std::fs::read_to_string("/proc/loadavg")?.trim());
        let began = std::time::Instant::now();
        for chunk in units.chunks(100) {
            let mut command = scene.checker.command(&scene.world, "the checker approves")?;
            for unit in chunk {
                command = command.changing(Changing::new(*unit).stating(text(scene.names.approval, "yes")?));
            }
            scene.applies(command, "an act of approvals").await?;
        }
        let ms = began.elapsed().as_millis().max(1);
        support::say!("load: g16: {UNITS} approvals in {} acts: {ms} ms, {} a second; host load average {}", UNITS / 100, u128::try_from(UNITS)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the acts a second"))?, std::fs::read_to_string("/proc/loadavg")?.trim());
        let began = std::time::Instant::now();
        let mut slowest = 0_u128;
        for unit in units.iter().take(REFUSED) {
            let one = std::time::Instant::now();
            scene.refuses(scene.maker_states(*unit, text(scene.names.approval, "again")?)?, &cause(OperatorRefusal::MustImply), "the maker approves").await?;
            slowest = slowest.max(one.elapsed().as_millis());
        }
        let ms = began.elapsed().as_millis().max(1);
        support::say!("load: g16: {REFUSED} refused approvals one act each: {ms} ms, {} a second, the slowest {slowest} ms; host load average {}", u128::try_from(REFUSED)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the acts a second"))?, std::fs::read_to_string("/proc/loadavg")?.trim());
        crate::common::writes_floor(REFUSED, ms)?;
        Ok(())
    })
}
