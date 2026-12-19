//! The UTC time formatter and the answer builder of the usage route (ADR 0008): microseconds since the epoch to `YYYY-MM-DDTHH:MM:SSZ`
//! and the start of its UTC calendar month, by integer arithmetic alone, and the answer's camelCase keys. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), String>`.

use contract::answer::{UsageAnswer, month_start_text, utc_text};
use contract::refusal::Refusal;
use serde_json::Value;

fn text(when: i64) -> Result<String, String> {
    utc_text(when).map_err(|refusal| format!("utc_text({when}) refused with {refusal:?}"))
}

fn month_start(when: i64) -> Result<String, String> {
    month_start_text(when).map_err(|refusal| format!("month_start_text({when}) refused with {refusal:?}"))
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value.get(name).ok_or_else(|| format!("no {name} in {value:?}"))
}

fn held_text<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    field(value, name)?.as_str().ok_or_else(|| format!("{name} is no text in {value:?}"))
}

#[test]
fn correct_utc_times_are_written_from_their_microseconds() -> Result<(), String> {
    let cases: [(i64, &str); 12] = [
        (0, "1970-01-01T00:00:00Z"),
        (999_999, "1970-01-01T00:00:00Z"),
        (1_000_000, "1970-01-01T00:00:01Z"),
        (1_000_001, "1970-01-01T00:00:01Z"),
        (946_684_799_000_000, "1999-12-31T23:59:59Z"),
        (951_827_696_000_000, "2000-02-29T12:34:56Z"),
        (1_709_251_199_000_000, "2024-02-29T23:59:59Z"),
        (1_709_251_200_000_000, "2024-03-01T00:00:00Z"),
        (1_769_903_999_000_000, "2026-01-31T23:59:59Z"),
        (1_797_338_096_000_000, "2026-12-15T12:34:56Z"),
        (253_402_300_799_000_000, "9999-12-31T23:59:59Z"),
        (253_402_300_799_999_999, "9999-12-31T23:59:59Z"),
    ];
    for (when, wanted) in cases {
        let shown = text(when)?;
        if shown != wanted {
            return Err(format!("utc_text({when}): want {wanted}, got {shown}"));
        }
    }
    Ok(())
}

#[test]
fn correct_every_month_of_2026_starts_at_its_first_utc_day() -> Result<(), String> {
    let months: [(i64, &str, &str); 12] = [
        (1_767_225_600_000_000, "2026-01-01T00:00:00Z", "2026-01-01T00:00:00Z"),
        (1_769_904_000_000_000, "2026-02-01T00:00:00Z", "2026-02-01T00:00:00Z"),
        (1_772_323_200_000_000, "2026-03-01T00:00:00Z", "2026-03-01T00:00:00Z"),
        (1_775_001_600_000_000, "2026-04-01T00:00:00Z", "2026-04-01T00:00:00Z"),
        (1_777_593_600_000_000, "2026-05-01T00:00:00Z", "2026-05-01T00:00:00Z"),
        (1_780_272_000_000_000, "2026-06-01T00:00:00Z", "2026-06-01T00:00:00Z"),
        (1_782_864_000_000_000, "2026-07-01T00:00:00Z", "2026-07-01T00:00:00Z"),
        (1_785_542_400_000_000, "2026-08-01T00:00:00Z", "2026-08-01T00:00:00Z"),
        (1_788_220_800_000_000, "2026-09-01T00:00:00Z", "2026-09-01T00:00:00Z"),
        (1_790_812_800_000_000, "2026-10-01T00:00:00Z", "2026-10-01T00:00:00Z"),
        (1_793_491_200_000_000, "2026-11-01T00:00:00Z", "2026-11-01T00:00:00Z"),
        (1_796_083_200_000_000, "2026-12-01T00:00:00Z", "2026-12-01T00:00:00Z"),
    ];
    for (when, wanted, start) in months {
        if text(when)? != wanted || month_start(when)? != start {
            return Err(format!("month start at {when}: want {wanted} and {start}, got {} and {}", text(when)?, month_start(when)?));
        }
    }
    for (when, start) in [(0, "1970-01-01T00:00:00Z"), (1_769_903_999_000_000, "2026-01-01T00:00:00Z")] {
        let shown = month_start(when)?;
        if shown != start {
            return Err(format!("month_start_text({when}): want {start}, got {shown}"));
        }
    }
    Ok(())
}

#[test]
fn connected_a_time_outside_the_four_digit_years_is_refused_time_beyond_range() -> Result<(), String> {
    for when in [-1_i64, -1_000_000_i64, i64::MIN, 253_402_300_800_000_000_i64, i64::MAX] {
        if !matches!(utc_text(when), Err(Refusal::TimeBeyondRange)) || !matches!(month_start_text(when), Err(Refusal::TimeBeyondRange)) {
            return Err(format!("utc_text({when}) and month_start_text({when}): want TimeBeyondRange"));
        }
    }
    Ok(())
}

#[test]
fn compatible_the_usage_answer_writes_its_camel_case_keys_and_every_meter() -> Result<(), String> {
    let now = 1_797_292_800_000_000_i64;
    let answer = UsageAnswer::of(48_234_496, now).map_err(|refusal| format!("UsageAnswer::of refused with {refusal:?}"))?;
    let shown = serde_json::to_value(&answer).map_err(|why| format!("the usage answer is no JSON: {why}"))?;
    let period = field(&shown, "period")?;
    if held_text(period, "start")? != "2026-12-01T00:00:00Z" || held_text(period, "end")? != "2026-12-15T00:00:00Z" {
        return Err(format!("the period: want December 2026 up to the read, got {period:?}"));
    }
    let database = field(&shown, "databaseBytes")?;
    if field(database, "value")?.as_u64() != Some(48_234_496)
        || held_text(database, "unit")? != "bytes"
        || held_text(database, "status")? != "measured"
        || held_text(database, "source")? != "postgres:pg_database_size"
        || held_text(database, "measuredAt")? != "2026-12-15T00:00:00Z"
    {
        return Err(format!("databaseBytes: got {database:?}"));
    }
    let unknown = [
        ("awakeSeconds", "seconds", "host:awake-ledger"),
        ("pausedSeconds", "seconds", "host:awake-ledger"),
        ("lastWakeAt", "time", "host:awake-ledger"),
        ("lastPauseAt", "time", "host:awake-ledger"),
        ("cpuSeconds", "seconds", "host:cgroup-cpu"),
        ("egressBytes", "bytes", "host:net-egress"),
        ("reads", "count", "front:request-ledger"),
        ("acts", "count", "front:request-ledger"),
        ("writes", "count", "engine:transaction-ledger"),
        ("monthlyActiveUsers", "count", "engine:signed-acts"),
    ];
    for (name, unit, source) in unknown {
        let meter = field(&shown, name)?;
        if field(meter, "value")? != &Value::Null
            || held_text(meter, "unit")? != unit
            || held_text(meter, "status")? != "unknown"
            || held_text(meter, "source")? != source
            || held_text(meter, "measuredAt")? != "2026-12-15T00:00:00Z"
        {
            return Err(format!("{name}: got {meter:?}"));
        }
    }
    Ok(())
}
