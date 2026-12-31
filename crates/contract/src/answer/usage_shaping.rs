//! Shapes a wall's usage from the folded ledger.

use crate::answer::monthly_active::MONTHLY_ACTIVE_SOURCE;
use crate::answer::month_bounds::month_bounds;
use crate::answer::usage::{UsageAnswer, UsageDayAnswer, UsageMeterAnswer, UsagePeriodAnswer, UsageTimeAnswer};
use crate::answer::utc_text::utc_text;
use crate::refusal::Refusal;
use crate::usage::last_at::LastAt;
use std::time::Duration;

impl UsageAnswer {
    /// The usage of a wall at `now` (microseconds since 1970-01-01T00:00:00Z): the current UTC calendar month's start and `now` as
    /// its end, `database_bytes` measured by `pg_database_size` and every other meter unknown because its counter does not exist yet
    /// (ADR 0008: never a zero for a missing counter), each day of the month listed with every meter unknown. Every meter's
    /// `measuredAt` is `now`. It is `with_folded` over a fold of no ledger, so the two answers have one maker.
    ///
    /// # Errors
    /// `TimeBeyondRange` when `now` is before 1970 or past the latest date the four-digit form writes.
    pub fn of(database_bytes: u64, now: i64) -> Result<Self, Refusal> {
        let (start_micros, end_micros) = month_bounds(now)?;
        // `day_spans` refuses only a backwards period, which `month_bounds` never makes, and a midnight past an i64 of
        // microseconds, which is a time beyond the range the answer writes.
        let folded = crate::usage::Folded::unknown(start_micros, end_micros).map_err(|_beyond| Refusal::TimeBeyondRange)?;
        Self::with_folded(database_bytes, &folded, now)
    }

    /// The usage of a wall at `now` with every meter read from the folded ledger (ADR 0008): the period is the current
    /// UTC calendar month from `month_bounds`, `database_bytes` is measured at the read, and each other meter is measured
    /// when its folded value is present or unknown when its source's segment is absent. A last wake or pause time is
    /// measured with a null value when the segment exists and holds no such event, and unknown when the segment is absent.
    /// `monthlyActiveUsers` is no segment of the ledger: it is unknown here, and measured only from the record
    /// (`with_monthly_active_users`). `days` lists each UTC day the fold holds, in order, each day's meters folded over that day
    /// alone and measured or unknown as the period's are. Every meter's `measuredAt` is `now`.
    ///
    /// # Errors
    /// `TimeBeyondRange` when `now`, a day's bound or a recorded event time is before 1970 or past the latest date the four-digit
    /// form writes.
    pub fn with_folded(database_bytes: u64, folded: &crate::usage::Folded, now: i64) -> Result<Self, Refusal> {
        let (start_micros, end_micros) = month_bounds(now)?;
        let start = utc_text(start_micros)?;
        let end = utc_text(end_micros)?;
        let period = UsagePeriodAnswer { start, end: end.clone() };
        let meter = |value: Option<u64>, unit: &str, source: &str| usage_meter(value, unit, source, &end);
        let mut days = Vec::with_capacity(folded.days.len());
        for day in &folded.days {
            days.push(UsageDayAnswer::of(day, &end)?);
        }
        let totals = &folded.totals;
        let timed = |at: &LastAt, source: &str| -> Result<UsageTimeAnswer, Refusal> {
            match at {
                LastAt::Unknown => Ok(UsageTimeAnswer {
                    value: None,
                    unit: String::from("time"),
                    status: String::from("unknown"),
                    source: String::from(source),
                    measured_at: end.clone(),
                }),
                LastAt::Never => Ok(UsageTimeAnswer {
                    value: None,
                    unit: String::from("time"),
                    status: String::from("measured"),
                    source: String::from(source),
                    measured_at: end.clone(),
                }),
                LastAt::At(micros) => Ok(UsageTimeAnswer {
                    value: Some(utc_text(*micros)?),
                    unit: String::from("time"),
                    status: String::from("measured"),
                    source: String::from(source),
                    measured_at: end.clone(),
                }),
            }
        };
        Ok(Self {
            period,
            database_bytes: meter(Some(database_bytes), "bytes", "postgres:pg_database_size"),
            awake_seconds: meter(seconds(totals.spent.as_ref().map(|spent| spent.awake)), "seconds", AWAKE_SOURCE),
            paused_seconds: meter(seconds(totals.spent.as_ref().map(|spent| spent.paused)), "seconds", AWAKE_SOURCE),
            last_wake_at: timed(&folded.last_wake_at, AWAKE_SOURCE)?,
            last_pause_at: timed(&folded.last_pause_at, AWAKE_SOURCE)?,
            cpu_seconds: meter(seconds(totals.cpu), "seconds", CPU_SOURCE),
            egress_bytes: meter(totals.egress, "bytes", EGRESS_SOURCE),
            reads: meter(totals.requested.as_ref().map(|requested| requested.reads), "count", REQUEST_SOURCE),
            acts: meter(totals.requested.as_ref().map(|requested| requested.acts), "count", REQUEST_SOURCE),
            writes: meter(totals.writes, "count", WRITES_SOURCE),
            monthly_active_users: meter(None, "count", MONTHLY_ACTIVE_SOURCE),
            head_store_bytes: meter(totals.head_store, "bytes", HEAD_STORE_SOURCE),
            inbound_bytes: meter(totals.ingress, "bytes", INGRESS_SOURCE),
            days,
            requests: meter(totals.answered.as_ref().map(|answered| answered.requests), "count", ANSWER_SOURCE),
            client_errors: meter(totals.answered.as_ref().map(|answered| answered.client_errors), "count", ANSWER_SOURCE),
            server_errors: meter(totals.answered.as_ref().map(|answered| answered.server_errors), "count", ANSWER_SOURCE),
        })
    }
}

/// Where the awake, paused, last wake and last pause meters come from: the host agent's wake and pause records.
const AWAKE_SOURCE: &str = "host:awake-ledger";
/// Where the CPU seconds meter comes from: the product's cgroup CPU counter on the host.
const CPU_SOURCE: &str = "host:cgroup-cpu";
/// Where the egress bytes meter comes from: the host gate's count of the bytes the front sent its clients.
const EGRESS_SOURCE: &str = "host:net-egress";
/// Where the inbound bytes meter comes from: the host gate's count of the bytes the clients sent the front.
const INGRESS_SOURCE: &str = "host:net-ingress";
/// Where the reads and acts meters come from: the front's request ledger.
const REQUEST_SOURCE: &str = "front:request-ledger";
/// Where the writes meter comes from: the applied acts the front's `apply` counted (ADR 0008).
const WRITES_SOURCE: &str = "engine:transaction-ledger";
/// Where the head store bytes meter comes from: the sealer's uploads to the head store.
const HEAD_STORE_SOURCE: &str = "sealer:head-store";
/// Where the requests, client errors and server errors meters come from: the requests the front answered to a proven key within its
/// limit, each with its status. A request no key proved and one over its key's limit is in the telemetry alone.
const ANSWER_SOURCE: &str = "front:answer-ledger";

/// The whole seconds a meter of time is answered in, or none when its segment is absent.
fn seconds(span: Option<Duration>) -> Option<u64> {
    span.map(|held| held.as_secs())
}

/// One meter of the usage ledger: measured at `value` when its segment holds it, unknown with a null value when the segment is
/// absent (ADR 0008: never a zero for a missing counter), measured at `measured_at`.
fn usage_meter(value: Option<u64>, unit: &str, source: &str, measured_at: &str) -> UsageMeterAnswer {
    let (number, status): (Option<serde_json::Number>, &str) = match value {
        Some(measured) => (Some(serde_json::Number::from(measured)), "measured"),
        None => (None, "unknown"),
    };
    UsageMeterAnswer { value: number, unit: String::from(unit), status: String::from(status), source: String::from(source), measured_at: String::from(measured_at) }
}

impl UsageDayAnswer {
    /// One day of the folded ledger, its meters measured at `measured_at`, the read's time.
    ///
    /// # Errors
    /// `TimeBeyondRange` when a bound of the day is before 1970 or past the latest date the four-digit form writes.
    fn of(day: &crate::usage::Day, measured_at: &str) -> Result<Self, Refusal> {
        let totals = &day.totals;
        let meter = |value: Option<u64>, unit: &str, source: &str| usage_meter(value, unit, source, measured_at);
        Ok(Self {
            start: utc_text(day.start_micros)?,
            end: utc_text(day.end_micros)?,
            awake_seconds: meter(seconds(totals.spent.as_ref().map(|spent| spent.awake)), "seconds", AWAKE_SOURCE),
            paused_seconds: meter(seconds(totals.spent.as_ref().map(|spent| spent.paused)), "seconds", AWAKE_SOURCE),
            cpu_seconds: meter(seconds(totals.cpu), "seconds", CPU_SOURCE),
            egress_bytes: meter(totals.egress, "bytes", EGRESS_SOURCE),
            inbound_bytes: meter(totals.ingress, "bytes", INGRESS_SOURCE),
            reads: meter(totals.requested.as_ref().map(|requested| requested.reads), "count", REQUEST_SOURCE),
            acts: meter(totals.requested.as_ref().map(|requested| requested.acts), "count", REQUEST_SOURCE),
            writes: meter(totals.writes, "count", WRITES_SOURCE),
            head_store_bytes: meter(totals.head_store, "bytes", HEAD_STORE_SOURCE),
            requests: meter(totals.answered.as_ref().map(|answered| answered.requests), "count", ANSWER_SOURCE),
            client_errors: meter(totals.answered.as_ref().map(|answered| answered.client_errors), "count", ANSWER_SOURCE),
            server_errors: meter(totals.answered.as_ref().map(|answered| answered.server_errors), "count", ANSWER_SOURCE),
        })
    }
}
