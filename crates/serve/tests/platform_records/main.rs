//! The probe of `serve::platform_records` (defects.md rows 129 to 136; founder, 2026-12-17: "all of them. put agents"): whether a wall
//! that is its own project, as the platform wall is, holds a support issue and an incident under the bars. One check per bar, named by
//! its prefix (core-rules.md); bars 11 to 14 are the build's own steps. Each check asserts the code that came back, never only
//! "refused". Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

mod scene;

use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use engine::outcome::Outcome;
use engine::read::Read;
use engine::walls::Walls;
use record::fact::FactRow;
use scene::{Wall, applied, engine, refused, secret, shown};
use serve::platform_records::{BODY, IncidentState, IssueState, RecordKinds, SEVERITY, Severity};
use std::sync::Arc;
use store::record::fact::FactColumn;
use store::stored::Cell;
use trigger::refusal::Refusal as TriggerRefusal;

/// The code of a state step the kind does not name (`Rule::StateStepNotAllowed`).
const STEP_NOT_ALLOWED: &str = "JG1250";

/// The body a raiser writes, which holds a person's mail address: what the record must never hold as plaintext.
const PERSONAL: &str = "my login as person@example.com fails since this morning";

/// The callers that race one move (core-rules.md bar 9: 20 or more).
const RACERS: usize = 20;

/// The starts the speed check times.
const TIMED: usize = 50;

/// The longest write the cell's floor allows at p99, in microseconds (founder-rulings.md#cell-and-scale, R15: "p99 write 50 ms").
const P99_WRITE_MICROS: u128 = 50_000;

/// A support issue raised on `wall` by a fresh raiser of a fresh organization about a fresh product, applied: its unit.
async fn raised(wall: &Wall, body: &str) -> Result<Uuid, String> {
    let start = wall.kinds.issue(id::issue(), id::issue(), id::issue(), &Severity::High, "sign-in", body).map_err(shown)?;
    let unit = start.unit();
    let _raised = applied(wall.writer.apply(wall.command("raises a support issue")?.starting(start)).await.map_err(shown)?, "the issue's raising")?;
    Ok(unit)
}

/// The issue `issue` on `wall` moved to `to`: the outcome.
async fn moved(wall: &Wall, issue: Uuid, to: &IssueState) -> Result<Outcome, String> {
    let change = RecordKinds::issue_moved(issue, to).map_err(shown)?;
    wall.writer.apply(wall.command("moves a support issue")?.changing(change)).await.map_err(shown)
}

/// Every fact row `unit` holds in `wall`, current and past, in their sealed order.
async fn rows_of(walls: &Walls, wall: &Wall, unit: Uuid) -> Result<Vec<FactRow<Marked>>, String> {
    let asked = Read::<FactRow<Marked>>::of().map_err(shown)?.equals(FactColumn::Unit, Cell::Id(unit));
    let mut rows: Vec<FactRow<Marked>> = walls.select(&wall.writer, &asked).await.map_err(shown)?;
    FactRow::in_sealed_order(&mut rows);
    Ok(rows)
}

/// The value `unit` holds now of `attribute` in `wall`.
async fn current(walls: &Walls, wall: &Wall, unit: Uuid, attribute: Uuid) -> Result<FactValue, String> {
    let rows = walls.current_facts(&wall.writer, unit).await.map_err(shown)?;
    let held: Vec<&FactRow<Marked>> = rows.iter().filter(|row| row.attribute() == attribute).collect();
    match held.as_slice() {
        [only] => Ok(only.value().clone()),
        other => Err(format!("want one current row of {attribute} on {unit}, got {}", other.len())),
    }
}

/// The text of a state, as a fact holds it.
fn state(text: &str) -> Result<FactValue, String> {
    FactValue::text(text).map_err(shown)
}

#[test]
fn correct_an_issue_moves_by_its_declared_steps_and_a_closed_issue_does_not_reopen() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, "a question").await?;
        let _answered = applied(moved(&wall, issue, &IssueState::Answered).await?, "open to answered")?;
        let _reopened = applied(moved(&wall, issue, &IssueState::Open).await?, "answered to open, the good case beside the refusal")?;
        let _answered = applied(moved(&wall, issue, &IssueState::Answered).await?, "open to answered again")?;
        let _closed = applied(moved(&wall, issue, &IssueState::Closed).await?, "answered to closed")?;
        let _refused = refused(moved(&wall, issue, &IssueState::Open).await?, STEP_NOT_ALLOWED, "closed to open")?;
        Ok(())
    })
}

#[test]
fn correct_an_incident_is_resolved_with_its_resolution_and_never_reopens() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let start = wall.kinds.incident(&Severity::Urgent, "the host stopped answering").map_err(shown)?;
        let incident = start.unit();
        let _opened = applied(wall.writer.apply(wall.command("opens an incident")?.starting(start)).await.map_err(shown)?, "the incident's opening")?;
        let resolve = RecordKinds::resolved(incident, "the host was replaced").map_err(shown)?;
        let _resolved = applied(wall.writer.apply(wall.command("resolves the incident")?.changing(resolve)).await.map_err(shown)?, "open to resolved")?;
        let reopen = engine::command::Changing::new(incident).stating(engine::command::FactAsk::new(
            contract::state::STATE,
            state(IncidentState::Open.text())?,
            record::fact::Stance::Assert,
        ));
        let _refused = refused(wall.writer.apply(wall.command("reopens the incident")?.changing(reopen)).await.map_err(shown)?, STEP_NOT_ALLOWED, "resolved to open")?;
        if current(&walls, &wall, incident, contract::state::STATE).await? == state(IncidentState::Resolved.text())? {
            Ok(())
        } else {
            Err(String::from("the refused reopening changed the incident's state"))
        }
    })
}

#[test]
fn private_an_issue_body_is_held_as_ciphertext_and_its_severity_as_plaintext() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, PERSONAL).await?;
        let rows = rows_of(&walls, &wall, issue).await?;
        let plain = FactValue::text(PERSONAL).map_err(shown)?;
        let bodies: Vec<&FactRow<Marked>> = rows.iter().filter(|row| row.attribute() == BODY).collect();
        let [body] = bodies.as_slice() else { return Err(format!("want one body row, got {}", bodies.len())) };
        let sealed = body.value().bytes_or(String::from("the body row is not the sealed bytes"))?;
        if *body.value() == plain || sealed.windows(PERSONAL.len()).any(|window| window == PERSONAL.as_bytes()) {
            return Err(String::from("the body is held as plaintext"));
        }
        // The control: a fact the kind does not mark sensitive is held as stated, so the check above can see plaintext.
        if current(&walls, &wall, issue, SEVERITY).await? == state(Severity::High.text())? { Ok(()) } else { Err(String::from("the severity is not held as stated")) }
    })
}

#[test]
fn immutable_a_move_adds_a_row_and_leaves_every_earlier_one() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, "a question").await?;
        let before = rows_of(&walls, &wall, issue).await?;
        let _answered = applied(moved(&wall, issue, &IssueState::Answered).await?, "open to answered")?;
        let _closed = applied(moved(&wall, issue, &IssueState::Closed).await?, "answered to closed")?;
        let after = rows_of(&walls, &wall, issue).await?;
        let kept = before.iter().all(|row| after.iter().any(|later| later.tx() == row.tx() && later.attribute() == row.attribute() && later.value() == row.value()));
        let states: Vec<FactValue> = after.iter().filter(|row| row.attribute() == contract::state::STATE).map(|row| row.value().clone()).collect();
        let want = vec![state(IssueState::Open.text())?, state(IssueState::Answered.text())?, state(IssueState::Closed.text())?];
        if kept && states == want { Ok(()) } else { Err(format!("want every earlier row kept and the states {want:?}, got kept {kept} and {states:?}")) }
    })
}

#[test]
fn ssot_the_current_state_is_the_last_stated_row() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, "a question").await?;
        let _answered = applied(moved(&wall, issue, &IssueState::Answered).await?, "open to answered")?;
        let rows = rows_of(&walls, &wall, issue).await?;
        let last = rows.iter().rfind(|row| row.attribute() == contract::state::STATE).map(|row| row.value().clone());
        let now = current(&walls, &wall, issue, contract::state::STATE).await?;
        if last == Some(now.clone()) && now == state(IssueState::Answered.text())? { Ok(()) } else { Err(format!("the current state {now:?} is not the last stated {last:?}")) }
    })
}

#[test]
fn atomic_a_refused_act_leaves_no_row_of_the_issue_it_raised() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let closed = raised(&wall, "a question").await?;
        let _closed = applied(moved(&wall, closed, &IssueState::Closed).await?, "open to closed")?;
        let fresh = wall.kinds.issue(id::issue(), id::issue(), id::issue(), &Severity::Low, "a second", "a second question").map_err(shown)?;
        let unit = fresh.unit();
        let reopen = RecordKinds::issue_moved(closed, &IssueState::Open).map_err(shown)?;
        let both = wall.command("raises an issue and reopens a closed one")?.starting(fresh).changing(reopen);
        let _refused = refused(wall.writer.apply(both).await.map_err(shown)?, STEP_NOT_ALLOWED, "the act that reopens a closed issue")?;
        let left = rows_of(&walls, &wall, unit).await?;
        if left.is_empty() { Ok(()) } else { Err(format!("the refused act left {} rows of the issue it raised", left.len())) }
    })
}

#[test]
fn isolated_another_wall_reads_none_of_an_issue() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let (one, other) = (Wall::founded(&walls).await?, Wall::founded(&walls).await?);
        let issue = raised(&one, PERSONAL).await?;
        let seen = walls.current_facts(&other.writer, issue).await.map_err(shown)?;
        let held = rows_of(&walls, &one, issue).await?;
        if seen.is_empty() && !held.is_empty() { Ok(()) } else { Err(format!("wall {} read {} rows of wall {}'s issue", other.id(), seen.len(), one.id())) }
    })
}

#[test]
fn enforced_an_act_signed_with_a_secret_the_operator_never_held_is_unproven() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let start = wall.kinds.issue(id::issue(), id::issue(), id::issue(), &Severity::Normal, "forged", "forged").map_err(shown)?;
        let unit = start.unit();
        let forged = wall.signed_with(&secret(), "raises a forged issue")?.starting(start);
        match wall.writer.apply(forged).await.map_err(shown)? {
            Outcome::Unproven(TriggerRefusal::ProofDoesNotMatch) => {}
            other @ (Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => {
                return Err(format!("want Unproven(ProofDoesNotMatch), got {other:?}"));
            }
        }
        let left = rows_of(&walls, &wall, unit).await?;
        if left.is_empty() { Ok(()) } else { Err(format!("the unproven act left {} rows", left.len())) }
    })
}

#[test]
fn audited_a_refused_move_is_its_own_transaction_with_its_cause() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, "a question").await?;
        let closed = applied(moved(&wall, issue, &IssueState::Closed).await?, "open to closed")?;
        let refusal = refused(moved(&wall, issue, &IssueState::Answered).await?, STEP_NOT_ALLOWED, "closed to answered")?;
        let audit = walls.attempts(&wall.writer).await.map_err(shown)?;
        let forged = wall.signed_with(&secret(), "raises a forged issue")?.starting(wall.kinds.issue(id::issue(), id::issue(), id::issue(), &Severity::Low, "f", "f").map_err(shown)?);
        let _unproven = wall.writer.apply(forged).await.map_err(shown)?;
        let after = walls.attempts(&wall.writer).await.map_err(shown)?;
        let held = after.held().iter().filter(|row| row.refusal() == TriggerRefusal::ProofDoesNotMatch).count();
        let before = audit.held().iter().filter(|row| row.refusal() == TriggerRefusal::ProofDoesNotMatch).count();
        if refusal != closed.transaction() && Some(held) == before.checked_add(1) {
            Ok(())
        } else {
            Err(format!("want a refusal transaction of its own and one more held attempt, got {refusal} beside {} and {before} then {held}", closed.transaction()))
        }
    })
}

#[test]
fn concurrent_racing_answers_of_one_issue_apply_once() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Arc::new(Wall::founded(&walls).await?);
        let issue = raised(&wall, "a question").await?;
        let barrier = Arc::new(tokio::sync::Barrier::new(RACERS));
        let mut racers = Vec::new();
        for _racer in 0..RACERS {
            let (wall, barrier) = (Arc::clone(&wall), Arc::clone(&barrier));
            let command = wall.command("answers the issue")?.changing(RecordKinds::issue_moved(issue, &IssueState::Answered).map_err(shown)?);
            racers.push(tokio::spawn(async move {
                let _waited = barrier.wait().await;
                wall.writer.apply(command).await.map_err(shown)
            }));
        }
        let (mut won, mut lost) = (Vec::new(), Vec::new());
        for racer in racers {
            let outcome = racer.await.map_err(shown)??;
            match outcome {
                Outcome::Applied(done) => won.push(done.transaction()),
                other @ (Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => lost.push(refused(other, STEP_NOT_ALLOWED, "a losing answer")?),
            }
        }
        if won.len() == 1 && won.len().checked_add(lost.len()) == Some(RACERS) {
            Ok(())
        } else {
            Err(format!("want 1 applied and the rest refused {STEP_NOT_ALLOWED}, got {} applied and {} refused", won.len(), lost.len()))
        }
    })
}

#[test]
fn connected_an_issue_naming_a_product_of_no_unit_is_refused() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let start = wall.kinds.issue(id::issue(), id::issue(), id::issue(), &Severity::Normal, "nowhere", "about a product no unit is").map_err(shown)?;
        match wall.writer.apply(wall.command("raises an issue about no product")?.starting(start)).await.map_err(shown)? {
            Outcome::Refused(_done) => Ok(()),
            other @ (Outcome::Applied(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => Err(format!("an issue naming a product of no unit was not refused: {other:?}")),
        }
    })
}

#[test]
fn speed_an_issue_is_raised_within_the_cells_write_floor() -> Result<(), String> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let mut took = Vec::new();
        for _start in 0..TIMED {
            let began = std::time::Instant::now();
            let _issue = raised(&wall, "a timed question").await?;
            took.push(began.elapsed().as_micros());
        }
        took.sort_unstable();
        let at = took.len().saturating_mul(99).div_euclid(100);
        let p99 = took.get(at).copied().ok_or_else(|| format!("no start timed at {at} of {}", took.len()))?;
        println!("platform_records speed: {TIMED} issue raisings, p99 {p99} microseconds");
        if p99 <= P99_WRITE_MICROS { Ok(()) } else { Err(format!("p99 {p99} microseconds over the floor's {P99_WRITE_MICROS}")) }
    })
}
