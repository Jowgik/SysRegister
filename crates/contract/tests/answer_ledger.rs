//! The requests a day of the usage answer (ADR 0008; defects.md row 145): each request the front answered is one line of the answer
//! ledger, folded by the class of its status over the month and over each of its days, and a day before the ledger's first line is
//! unknown, never a zero. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::id;
use contract::answer::UsageAnswer;
use contract::usage::{Entry, Ledger, Source};
use serde_json::Value;
use std::fmt::Debug;
use std::path::PathBuf;

/// Microseconds in one second.
const SECOND: i64 = 1_000_000;

/// Microseconds in one UTC day.
const DAY: i64 = 86_400 * SECOND;

/// 2026-12-01T00:00:00Z.
const START: i64 = 1_796_083_200 * SECOND;

/// The three meters the answer ledger gives.
const METERS: [&str; 3] = ["requests", "clientErrors", "serverErrors"];

fn shown<T: Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A ledger folder of its own under the system's temporary folder, removed when dropped.
#[derive(Debug)]
struct Folder {
    path: PathBuf,
}

impl Folder {
    fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!("sreg-answer-ledger-{}", id::issue()));
        std::fs::create_dir(&path).map_err(shown)?;
        Ok(Self { path })
    }

    fn ledger(&self) -> Ledger {
        Ledger::at(self.path.clone())
    }

    /// One request answered `status`, `seconds` after the start of the day `day` of the month, counted from 0.
    fn answered(&self, day: i64, seconds: i64, status: u16) -> Result<(), String> {
        self.ledger().record(at(day, seconds)?, Source::AnswerLedger, Entry::Answered(status)).map_err(shown)
    }

    /// The usage answer read `seconds` after the start of the day `day`.
    fn answer(&self, day: i64, seconds: i64) -> Result<Value, String> {
        let now = at(day, seconds)?;
        let folded = self.ledger().fold(START, now).map_err(shown)?;
        serde_json::to_value(UsageAnswer::with_folded(0, &folded, now).map_err(shown)?).map_err(shown)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(&self.path);
    }
}

fn at(day: i64, seconds: i64) -> Result<i64, String> {
    let from_start = day.checked_mul(DAY).and_then(|days| seconds.checked_mul(SECOND).and_then(|micros| days.checked_add(micros)));
    from_start.and_then(|offset| START.checked_add(offset)).ok_or_else(|| format!("no instant {seconds} s into day {day}"))
}

/// One meter as an answer shows it: its status and its value.
#[derive(Debug, PartialEq, Eq)]
struct Meter {
    status: String,
    value: Option<u64>,
}

/// The three meters of `holder`.
fn meters(holder: &Value) -> Result<Vec<Meter>, String> {
    METERS
        .iter()
        .map(|name| {
            let meter = holder.get(name).ok_or_else(|| format!("no {name} in {holder}"))?;
            if meter.get("source").and_then(Value::as_str) != Some("front:answer-ledger") {
                return Err(format!("{name}: want the source front:answer-ledger, got {meter}"));
            }
            let status = meter.get("status").and_then(Value::as_str).ok_or_else(|| format!("no status in {meter}"))?;
            Ok(Meter { status: String::from(status), value: meter.get("value").and_then(Value::as_u64) })
        })
        .collect()
}

/// Three measured meters: the requests, the 4xx and the 5xx.
fn measured(requests: u64, client: u64, server: u64) -> Vec<Meter> {
    [requests, client, server].into_iter().map(|count| Meter { status: String::from("measured"), value: Some(count) }).collect()
}

/// Three meters nothing measured.
fn unknown() -> Vec<Meter> {
    METERS.iter().map(|_meter| Meter { status: String::from("unknown"), value: None }).collect()
}

/// The meters of each day of `answer`, in order.
fn days(answer: &Value) -> Result<Vec<Vec<Meter>>, String> {
    answer.get("days").and_then(Value::as_array).ok_or_else(|| format!("no days in {answer}"))?.iter().map(meters).collect()
}

/// Each day holds its own requests by their status, the month holds them all, a day between two with requests holds a measured zero, and
/// the day before the first line is unknown: nothing counted then.
#[test]
fn correct_the_requests_of_each_day_are_kept_by_the_class_of_their_status() -> Result<(), String> {
    let folder = Folder::new()?;
    for (seconds, status) in [(10, 200), (20, 200), (30, 404), (40, 409), (50, 500)] {
        folder.answered(1, seconds, status)?;
    }
    folder.answered(3, 5, 200)?;
    folder.answered(3, 6, 503)?;
    let answer = folder.answer(3, 60)?;
    let want = vec![unknown(), measured(5, 2, 1), measured(0, 0, 0), measured(2, 0, 1)];
    if days(&answer)? != want {
        return Err(format!("the days: want {want:?}, got {:?}", days(&answer)?));
    }
    if meters(&answer)? != measured(7, 2, 2) {
        return Err(format!("the month: want 7 requests, 2 answered 4xx and 2 answered 5xx, got {:?}", meters(&answer)?));
    }
    Ok(())
}

/// A product whose front has written no line answers unknown for the month and each day, whatever the other segments hold.
#[test]
fn correct_a_ledger_with_no_answered_request_is_unknown_and_never_zero() -> Result<(), String> {
    let folder = Folder::new()?;
    folder.ledger().record(at(0, 1)?, Source::RequestLedger, Entry::Reads(1)).map_err(shown)?;
    let answer = folder.answer(0, 60)?;
    if meters(&answer)? != unknown() || days(&answer)? != vec![unknown()] {
        return Err(format!("no answered request: want every meter unknown, got {answer}"));
    }
    Ok(())
}

/// The answer ledger holds answered requests alone, and no other segment takes one: an entry under another source is refused.
#[test]
fn enforced_an_answered_request_is_written_to_its_own_segment_alone() -> Result<(), String> {
    let folder = Folder::new()?;
    if folder.ledger().record(at(0, 1)?, Source::RequestLedger, Entry::Answered(200)).is_ok() {
        return Err(String::from("an answered request was written to the request ledger"));
    }
    if folder.ledger().record(at(0, 1)?, Source::AnswerLedger, Entry::Reads(1)).is_ok() {
        return Err(String::from("a read was written to the answer ledger"));
    }
    Ok(())
}
