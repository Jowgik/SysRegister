//! The probe of `serve::platform_records` (defects.md rows 129 to 136; founder, 2026-12-17: "all of them. put agents"): whether a wall
//! that is its own project, as the platform wall is, holds a support issue and an incident under the bars. One check per bar, named by
//! its prefix (core-rules.md); bars 11 to 14 are the build's own steps. Each check asserts the code that came back, never only
//! "refused". Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod scene;

use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use engine::outcome::Outcome;
use engine::read::Read;
use engine::walls::Walls;
use engine::writer::Clock;
use record::fact::FactRow;
use scene::{Wall, applied, engine, refused, secret};
use serve::platform_records::{BODY, IncidentState, IssueState, RecordKinds, SEVERITY, Severity};
use std::sync::Arc;
use store::record::fact::FactColumn;
use store::stored::Cell;
use support::failure::Failure;
use trigger::refusal::Refusal as TriggerRefusal;

/// The code of a state step the kind does not name (`Rule::StateStepNotAllowed`).
const STEP_NOT_ALLOWED: &str = "JG1250";
/// The code of a change that leaves every unit as it was (`TransactionRefusal::ChangesNothing`).
const CHANGES_NOTHING: &str = "JG512";
/// The code of a start that names a unit no wall holds (`Rule::LinkTargetUnknown`).
const LINK_TARGET_UNKNOWN: &str = "JG1352";

/// The body a raiser writes, which holds a person's mail address: what the record must never hold as plaintext.
const PERSONAL: &str = "my login as person@example.com fails since this morning";

/// The callers that race one move (core-rules.md bar 9: 20 or more).
const RACERS: usize = 20;

/// The starts the speed check times.
const TIMED: usize = 50;

/// The longest write the cell's floor allows at p99, in microseconds (founder-rulings.md#cell-and-scale, R15: "p99 write 50 ms").
const P99_WRITE_MICROS: u128 = 50_000;

/// A support issue raised on `wall` about its product, applied: its unit.
async fn raised(wall: &Wall, body: &str) -> Result<Uuid, Failure> {
    wall.raise(wall.product, &Severity::High, "sign-in", body).await
}

/// The issue `issue` on `wall` moved to `to`: the outcome.
async fn moved(wall: &Wall, issue: Uuid, to: &IssueState) -> Result<Outcome, Failure> {
    let change = RecordKinds::issue_moved(issue, to)?;
    Ok(wall.writer.apply(wall.command("moves a support issue")?.changing(change)).await?)
}

/// Every fact row `unit` holds in `wall`, current and past, in their sealed order.
async fn rows_of(walls: &Walls, wall: &Wall, unit: Uuid) -> Result<Vec<FactRow<Marked>>, Failure> {
    let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(unit));
    let mut rows: Vec<FactRow<Marked>> = walls.select(&wall.writer, &asked).await?;
    FactRow::in_sealed_order(&mut rows);
    Ok(rows)
}

/// The value `unit` holds now of `attribute` in `wall`.
async fn current(walls: &Walls, wall: &Wall, unit: Uuid, attribute: Uuid) -> Result<FactValue, Failure> {
    let rows = walls.current_facts(&wall.writer, unit).await?;
    let held: Vec<&FactRow<Marked>> = rows.iter().filter(|row| row.attribute() == attribute).collect();
    match held.as_slice() {
        [only] => Ok(only.value().clone()),
        other => Err(Failure::unequal("the count of current rows of the attribute on the unit", &1_usize, &other.len()).within(&(attribute, unit))),
    }
}

/// The text of a state, as a fact holds it.
fn state(text: &str) -> Result<FactValue, Failure> {
    Ok(FactValue::text(text)?)
}

#[test]
fn correct_an_issue_moves_by_its_declared_steps_and_a_closed_issue_does_not_reopen() -> Result<(), Failure> {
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
fn correct_an_incident_is_resolved_with_its_resolution_and_never_reopens() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let start = wall.kinds.incident(&Severity::Urgent, "the host stopped answering")?;
        let incident = start.unit();
        let _opened = applied(wall.writer.apply(wall.command("opens an incident")?.starting(start)).await?, "the incident's opening")?;
        let resolve = RecordKinds::resolved(incident, "the host was replaced")?;
        let _resolved = applied(wall.writer.apply(wall.command("resolves the incident")?.changing(resolve)).await?, "open to resolved")?;
        let reopen = engine::command::Changing::new(incident).stating(engine::command::FactAsk::new(
            contract::state::STATE,
            state(IncidentState::Open.text())?,
            record::fact::Stance::Assert,
        ));
        let _refused = refused(wall.writer.apply(wall.command("reopens the incident")?.changing(reopen)).await?, STEP_NOT_ALLOWED, "resolved to open")?;
        let (now, want) = (current(&walls, &wall, incident, contract::state::STATE).await?, state(IncidentState::Resolved.text())?);
        if now == want {
            Ok(())
        } else {
            Err(Failure::unequal("the incident's state after the refused reopening", &want, &now))
        }
    })
}

#[test]
fn private_an_issue_body_is_held_as_ciphertext_and_its_severity_as_plaintext() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, PERSONAL).await?;
        let rows = rows_of(&walls, &wall, issue).await?;
        let plain = FactValue::text(PERSONAL)?;
        let bodies: Vec<&FactRow<Marked>> = rows.iter().filter(|row| row.attribute() == BODY).collect();
        let [body] = bodies.as_slice() else { return Err(Failure::unequal("the count of body rows", &1, &bodies.len())) };
        let sealed = body.value().bytes_or(Failure::missing("sealed bytes in the body row", body.value()))?;
        if *body.value() == plain || sealed.windows(PERSONAL.len()).any(|window| window == PERSONAL.as_bytes()) {
            return Err(Failure::standing("a body held as plaintext", &[body.value()]));
        }
        // The control: a fact the kind does not mark sensitive is held as stated, so the check above can see plaintext.
        let (held, want) = (current(&walls, &wall, issue, SEVERITY).await?, state(Severity::High.text())?);
        if held == want { Ok(()) } else { Err(Failure::unequal("the severity, held as stated", &want, &held)) }
    })
}

#[test]
fn immutable_a_move_adds_a_row_and_leaves_every_earlier_one() -> Result<(), Failure> {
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
        if kept && states == want { Ok(()) } else { Err(Failure::unequal("whether every earlier row is kept, and the states", &(true, &want), &(kept, &states))) }
    })
}

#[test]
fn ssot_the_current_state_is_the_last_stated_row() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let issue = raised(&wall, "a question").await?;
        let _answered = applied(moved(&wall, issue, &IssueState::Answered).await?, "open to answered")?;
        let rows = rows_of(&walls, &wall, issue).await?;
        let last = rows.iter().rfind(|row| row.attribute() == contract::state::STATE).map(|row| row.value().clone());
        let now = current(&walls, &wall, issue, contract::state::STATE).await?;
        let want = state(IssueState::Answered.text())?;
        if last == Some(now.clone()) && now == want { Ok(()) } else { Err(Failure::unequal("the last stated state and the current one, each", &want, &(&last, &now))) }
    })
}

#[test]
fn atomic_a_refused_act_leaves_no_row_of_the_issue_it_raised() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let refused_start = wall.kinds.issue_in_state(IssueState::Closed.text(), &Severity::Low, "a second", "a second question")?;
        let unit = refused_start.unit();
        let start = wall.command("starts an issue in a state that is not its first state")?.starting(refused_start);
        let _refused = refused(wall.writer.apply(start).await?, "JG1209", "the issue started in a state that is not its first state")?;
        let left = rows_of(&walls, &wall, unit).await?;
        if left.is_empty() { Ok(()) } else { Err(Failure::standing("a row the refused act left of the issue it raised", &left)) }
    })
}

#[test]
fn isolated_another_wall_reads_none_of_an_issue() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let (one, other) = (Wall::founded(&walls).await?, Wall::founded(&walls).await?);
        let issue = raised(&one, PERSONAL).await?;
        let seen = walls.current_facts(&other.writer, issue).await?;
        let held = rows_of(&walls, &one, issue).await?;
        if seen.is_empty() && !held.is_empty() { Ok(()) } else { Err(Failure::unequal("the rows another wall reads of an issue, and those its own wall holds", "none, and at least one", &(&seen, &held)).within(&(other.id(), one.id()))) }
    })
}

#[test]
fn enforced_an_act_signed_with_a_secret_the_operator_never_held_is_unproven() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let start = wall.kinds.issue_in_state(IssueState::Open.text(), &Severity::Normal, "forged", "forged")?;
        let unit = start.unit();
        let forged = wall.signed_with(&secret(), "raises a forged issue")?.starting(start);
        match wall.writer.apply(forged).await? {
            Outcome::Unproven(TriggerRefusal::ProofDoesNotMatch) => {}
            other @ (Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => {
                return Err(Failure::unrefused(&TriggerRefusal::ProofDoesNotMatch, &other));
            }
        }
        let left = rows_of(&walls, &wall, unit).await?;
        if left.is_empty() { Ok(()) } else { Err(Failure::standing("a row the unproven act left", &left)) }
    })
}

#[test]
fn audited_a_refused_move_is_its_own_transaction_with_its_cause() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Box::pin(Wall::founded_on(&walls, Clock::Hand)).await?;
        let issue = raised(&wall, "a question").await?;
        let closed = applied(moved(&wall, issue, &IssueState::Closed).await?, "open to closed")?;
        let refusal = refused(moved(&wall, issue, &IssueState::Answered).await?, STEP_NOT_ALLOWED, "closed to answered")?;
        let audit = walls.attempts(&wall.writer).await?;
        let forged = wall.signed_with(&secret(), "raises a forged issue")?.starting(wall.kinds.issue_in_state(IssueState::Open.text(), &Severity::Low, "f", "f")?);
        let _unproven = wall.writer.apply(forged).await?;
        wall.writer.minute().await?;
        let after = walls.attempts(&wall.writer).await?;
        let held = after.held().iter().filter(|row| row.refusal() == TriggerRefusal::ProofDoesNotMatch).count();
        let before = audit.held().iter().filter(|row| row.refusal() == TriggerRefusal::ProofDoesNotMatch).count();
        if refusal != closed.transaction() && Some(held) == before.checked_add(1) {
            Ok(())
        } else {
            Err(Failure::unequal("the refusal's transaction, not the closing's, and the count of held attempts, one more than before", &(closed.transaction(), before), &(refusal, held)))
        }
    })
}

#[test]
fn concurrent_racing_answers_of_one_issue_apply_once() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Arc::new(Wall::founded(&walls).await?);
        let issue = raised(&wall, "a question").await?;
        let barrier = Arc::new(tokio::sync::Barrier::new(RACERS));
        let mut racers = Vec::new();
        for _racer in 0..RACERS {
            let (wall, barrier) = (Arc::clone(&wall), Arc::clone(&barrier));
            let command = wall.command("answers the issue")?.changing(RecordKinds::issue_moved(issue, &IssueState::Answered)?);
            racers.push(tokio::spawn(async move {
                let _waited = barrier.wait().await;
                wall.writer.apply(command).await
            }));
        }
        let (mut won, mut lost) = (Vec::new(), Vec::new());
        for racer in racers {
            let outcome = racer.await??;
            match outcome {
                Outcome::Applied(done) => won.push(done.transaction()),
                other @ (Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => lost.push(refused(other, CHANGES_NOTHING, "a losing answer")?),
            }
        }
        if won.len() == 1 && won.len().checked_add(lost.len()) == Some(RACERS) {
            Ok(())
        } else {
            Err(Failure::unequal("the count applied, and the count applied and refused together", &(1_usize, Some(RACERS)), &(won.len(), won.len().checked_add(lost.len()))))
        }
    })
}

#[test]
fn connected_an_issue_naming_a_product_of_no_unit_is_refused() -> Result<(), Failure> {
    support::project::run(async {
        let walls = engine().await?;
        let wall = Wall::founded(&walls).await?;
        let body = wall.issue_body(id::issue(), &Severity::Normal, "nowhere", "about a product no unit is")?;
        match wall.written(body, Operation::Start).await? {
            Outcome::Refused(done) if done.cause().code() == LINK_TARGET_UNKNOWN => Ok(()),
            other @ (Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => Err(Failure::unequal("the refusal of an issue that names a product of no unit", LINK_TARGET_UNKNOWN, &other)),
        }
    })
}

#[test]
fn speed_an_issue_is_raised_within_the_cells_write_floor() -> Result<(), Failure> {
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
        let at = took.len().checked_mul(99).ok_or_else(|| Failure::overflow("the count of starts"))?.div_euclid(100);
        let p99 = took.get(at).copied().ok_or_else(|| Failure::missing("start timed at this place", &took).within(&at))?;
        std::io::Write::write_all(&mut std::io::stdout(), format!("platform_records speed: {TIMED} issue raisings, p99 {p99} microseconds\n").as_bytes())?;
        if p99 <= P99_WRITE_MICROS { Ok(()) } else { Err(Failure::unequal("the microseconds of the p99 write, at most the floor's", &P99_WRITE_MICROS, &p99)) }
    })
}
