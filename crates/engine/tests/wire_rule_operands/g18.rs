//! G18: a series number. The issued invoices of a series node are numbered exactly 1 to their count.

use crate::bars::{self, Item, Made, Mixed};
use crate::common::run;
use crate::scene::Scene;
use engine::cause::Cause;
use engine::command::Command;
use engine::kind_rules::refusal::Rule;
use support::failure::Failure;

fn held() -> Cause {
    Cause::Kind(Rule::Unit(unit::refusal::Refusal::Operator(operators::refusal::Refusal::MustImply)))
}

struct Series;

impl Item for Series {
    const NAME: &'static str = "g18";
    const KIND: &'static str = "invoice";
    const UPGRADES: &'static str = "series";

    async fn good(scene: &Scene) -> Result<Made, Failure> {
        let (one, two) = (scene.drafted(1).await?, scene.drafted(2).await?);
        let _node = scene.series_of(&one, &[&two]).await?;
        scene.applies(scene.issues(&one)?, "the first invoice is issued").await?;
        Ok(Made { command: scene.issues(&two)?, unit: two.unit(), agent: scene.world.agent })
    }

    async fn bad(scene: &Scene) -> Result<(Made, Cause), Failure> {
        let (one, two) = (scene.drafted(1).await?, scene.drafted(2).await?);
        let _node = scene.series_of(&one, &[&two]).await?;
        Ok((Made { command: scene.issues(&two)?, unit: two.unit(), agent: scene.world.agent }, held()))
    }

    async fn mixed(scene: &Scene) -> Result<Mixed, Failure> {
        let (one, two, five) = (scene.drafted(1).await?, scene.drafted(2).await?, scene.drafted(5).await?);
        let _node = scene.series_of(&one, &[&two, &five]).await?;
        scene.applies(scene.issues(&one)?, "the first invoice is issued").await?;
        let both = scene.world.command("issues two", Vec::new())?
            .changing(engine::command::Changing::new(two.unit()).stating(crate::scene::text(scene.names.state, "issued")?))
            .changing(engine::command::Changing::new(five.unit()).stating(crate::scene::text(scene.names.state, "issued")?));
        Ok(Mixed { command: both, cause: held(), untouched: vec![two.unit(), five.unit()], good_alone: scene.issues(&two)? })
    }

    async fn racers(scene: &Scene) -> Result<Option<(Command, Command, Cause)>, Failure> {
        let (one, left, right) = (scene.drafted(1).await?, scene.drafted(2).await?, scene.drafted(2).await?);
        let _node = scene.series_of(&one, &[&left, &right]).await?;
        scene.applies(scene.issues(&one)?, "the first invoice is issued").await?;
        Ok(Some((scene.issues(&left)?, scene.issues(&right)?, held())))
    }
}

#[test]
fn immutable_g18_a_refused_issue_writes_nothing_and_a_forged_fact_is_named_by_the_seal() -> Result<(), Failure> {
    run(bars::immutable::<Series>())
}

#[test]
fn deterministic_g18_a_writer_opened_from_the_record_judges_a_series_as_the_first_did() -> Result<(), Failure> {
    run(bars::deterministic::<Series>())
}

#[test]
fn deterministic_g18_a_replay_on_a_second_database_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(bars::replay::<Series>())
}

#[test]
fn ssot_g18_the_series_rules_are_one_declaration_and_a_move_to_version_two_touches_no_unit_row() -> Result<(), Failure> {
    run(bars::ssot::<Series>())
}

#[test]
fn connected_g18_the_invoice_holds_its_kind_and_the_series_node_holds_its_own() -> Result<(), Failure> {
    run(async {
        bars::connected::<Series>().await?;
        let scene = Scene::new().await?;
        let (one, two) = (scene.drafted(1).await?, scene.drafted(2).await?);
        let node = scene.series_of(&one, &[&two]).await?;
        let headers: Vec<node::Header<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::node::Column::Table).await?;
        let under = headers.iter().find(|header| header.id() == node.id()).map(node::Header::under).map(|under| (under.name().to_owned(), under.version()));
        support::say!("connected: g18: the series node row holds {under:?}");
        if under == Some((String::from("series"), 1)) { Ok(()) } else { Err(Failure::unequal("the kind the series node holds", &("series", 1_i32), &under)) }
    })
}

#[test]
fn enforced_g18_a_refused_issue_writes_no_unit_and_a_foreign_act_is_unproven() -> Result<(), Failure> {
    run(bars::enforced::<Series>())
}

#[test]
fn atomic_g18_two_issues_that_leave_a_gap_in_one_act_leave_neither() -> Result<(), Failure> {
    run(bars::atomic::<Series>())
}

#[test]
fn isolated_g18_series_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(bars::isolated::<Series>())
}

#[test]
fn concurrent_g18_two_issues_of_one_number_race_in_twenty_rounds_and_exactly_one_applies() -> Result<(), Failure> {
    run(bars::concurrent::<Series>())
}

#[test]
fn audited_g18_each_issue_is_recorded_with_its_cause_its_reason_and_its_agent() -> Result<(), Failure> {
    run(bars::audited::<Series>())
}

#[test]
fn correct_g18_a_series_holds_one_to_n_and_refuses_a_gap_a_repeat_a_start_past_one_and_a_leave_that_breaks_it() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let empty = scene.drafted(9).await?;
        let _alone = scene.series_of(&empty, &[]).await?;
        let (one, two, three) = (scene.drafted(1).await?, scene.drafted(2).await?, scene.drafted(3).await?);
        let node = scene.series_of(&one, &[&two, &three]).await?;
        scene.refuses(scene.issues(&three)?, &held(), "a gap: 3 issued before 2").await?;
        scene.applies(scene.issues(&one)?, "1").await?;
        scene.applies(scene.issues(&two)?, "1 and 2").await?;
        scene.applies(scene.issues(&three)?, "1 to 3").await?;
        let again = scene.drafted(3).await?;
        scene.applies(scene.world.command("joins", Vec::new())?.joining(&again, &node), "a draft joins, outside the series").await?;
        scene.refuses(scene.issues(&again)?, &held(), "a repeat: 3 twice").await?;
        scene.refuses(scene.world.command("leaves", Vec::new())?.leaving(&one, &node), &held(), "invoice 1 leaves the series and breaks it").await?;
        let late = scene.drafted(2).await?;
        let _second = scene.series_of(&late, &[]).await?;
        scene.refuses(scene.issues(&late)?, &held(), "a series starting at 2").await?;
        support::say!("correct: g18: 1 to 3 applied; a gap, a repeat, a leave that breaks the series and a start at 2 are refused {}", held().code());
        Ok(())
    })
}

#[test]
fn compile_proof_g18_the_distinct_fold_is_matched_whole_or_the_program_is_refused() -> Result<(), Failure> {
    crate::proof::run_programs("g18", &["operators/fold-matched-without-distinct.rs", "operators/operator-types-are-send-and-sync-compiles.rs"])
}

#[test]
fn load_g18_a_series_of_one_thousand_invoices_issued_one_act_each_and_two_hundred_refused_run_locally() -> Result<(), Failure> {
    run(async {
        const INVOICES: usize = 1_000;
        const REFUSED: usize = 200;
        let scene = Scene::new().await?;
        let mut drafts = Vec::new();
        for held in 1..=INVOICES {
            drafts.push(scene.drafted(i64::try_from(held)?).await?);
        }
        let (first, rest) = drafts.split_first().ok_or_else(|| Failure::missing("first invoice", &INVOICES))?;
        let (beside, later) = rest.split_at(99);
        let node = scene.series_of(first, &beside.iter().collect::<Vec<_>>()).await?;
        for chunk in later.chunks(100) {
            let mut joins = scene.world.command("joins the series", Vec::new())?;
            for draft in chunk {
                joins = joins.joining(draft, &node);
            }
            scene.applies(joins, "an act of joins").await?;
        }
        support::say!("load: g18: host load average {}", std::fs::read_to_string("/proc/loadavg")?.trim());
        let began = std::time::Instant::now();
        for draft in &drafts {
            scene.applies(scene.issues(draft)?, "an invoice is issued in order").await?;
        }
        let ms = began.elapsed().as_millis().max(1);
        support::say!("load: g18: {INVOICES} invoices issued one act each, the series judged whole each time: {ms} ms, {} a second; host load average {}", u128::try_from(INVOICES)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the acts a second"))?, std::fs::read_to_string("/proc/loadavg")?.trim());
        crate::common::writes_floor(INVOICES, ms)?;
        let began = std::time::Instant::now();
        for _each in 0..REFUSED {
            let repeat = scene.drafted(1).await?;
            scene.applies(scene.world.command("joins", Vec::new())?.joining(&repeat, &node), "a draft joins").await?;
            scene.refuses(scene.issues(&repeat)?, &held(), "a repeated number").await?;
        }
        let ms = began.elapsed().as_millis().max(1);
        support::say!("load: g18: {REFUSED} refused issues in {ms} ms; host load average {}", std::fs::read_to_string("/proc/loadavg")?.trim());
        Ok(())
    })
}
