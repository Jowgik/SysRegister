//! Folds the awake ledger over a span.

use crate::usage::entry::Entry;
use crate::usage::line::Line;
use std::io::{Error, ErrorKind};
use std::time::Duration;

/// The state a wake or pause event leaves the product in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WakeState {
    /// Awake from the event until the next pause.
    Awake,
    /// Paused from the event until the next wake.
    Paused,
}

/// How a product spent one span, each time in whole seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spent {
    /// How long the product was awake.
    pub(crate) awake: Duration,
    /// How long the product was paused.
    pub(crate) paused: Duration,
}

/// What the awake ledger folds to over one span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwakeFold {
    /// How the product spent the span.
    pub(super) spent: Spent,
    /// The latest wake at or before the span's end, in the ledger's microseconds.
    pub(super) last_wake: Option<i64>,
    /// The latest pause at or before the span's end, in the ledger's microseconds.
    pub(super) last_pause: Option<i64>,
}

/// Folds the awake ledger: time awake, time paused, latest wake and latest pause. The spans are summed in the ledger's
/// microseconds and each total is answered in whole seconds, the part below a second left out.
pub(super) fn fold_awake(lines: &[Line], start_micros: i64, end_micros: i64) -> Result<AwakeFold, Error> {
    let mut events: Vec<(i64, WakeState)> = Vec::new();
    for parsed in lines {
        let state = match parsed.entry {
            Entry::Wake => WakeState::Awake,
            Entry::Pause => WakeState::Paused,
            Entry::CpuSeconds(_value)
            | Entry::EgressBytes(_value)
            | Entry::IngressBytes(_value)
            | Entry::Reads(_value)
            | Entry::Acts(_value)
            | Entry::Writes(_value)
            | Entry::HeadStoreBytes(_value)
            | Entry::GateTimeouts(_value) => {
                return Err(Error::new(ErrorKind::InvalidData, "a usage entry is not a wake or a pause"));
            }
            Entry::Answered(_status) => {
                return Err(Error::new(ErrorKind::InvalidData, "a usage entry is not a wake or a pause"));
            }
        };
        events.push((parsed.at_micros, state));
    }
    events.sort_by_key(|event| event.0);
    let mut awake: u64 = 0;
    let mut paused: u64 = 0;
    let mut last_wake: Option<i64> = None;
    let mut last_pause: Option<i64> = None;
    let mut current: Option<WakeState> = None;
    let mut since = start_micros;
    for (at, state) in events {
        if at <= end_micros {
            match state {
                WakeState::Awake => last_wake = Some(at),
                WakeState::Paused => last_pause = Some(at),
            }
        }
        if at < start_micros {
            current = Some(state);
            continue;
        }
        if at >= end_micros {
            continue;
        }
        match current {
            Some(WakeState::Awake) => add_elapsed(&mut awake, since, at)?,
            Some(WakeState::Paused) => add_elapsed(&mut paused, since, at)?,
            None => {}
        }
        current = Some(state);
        since = at;
    }
    match current {
        Some(WakeState::Awake) => add_elapsed(&mut awake, since, end_micros)?,
        Some(WakeState::Paused) => add_elapsed(&mut paused, since, end_micros)?,
        None => {}
    }
    Ok(AwakeFold { spent: Spent { awake: whole_seconds(awake), paused: whole_seconds(paused) }, last_wake, last_pause })
}

/// The whole seconds in `micros` microseconds.
const fn whole_seconds(micros: u64) -> Duration {
    Duration::from_secs(Duration::from_micros(micros).as_secs())
}

/// Adds the span from `from` to `to` to `total`.
fn add_elapsed(total: &mut u64, from: i64, to: i64) -> Result<(), Error> {
    if to < from {
        return Err(Error::new(ErrorKind::InvalidInput, "a usage period runs backwards"));
    }
    let span = to.checked_sub(from).ok_or(Error::new(ErrorKind::InvalidData, "a usage time overflowed"))?;
    let extra = u64::try_from(span).map_err(|err| Error::new(ErrorKind::InvalidData, err))?;
    let sum = total.checked_add(extra).ok_or(Error::new(ErrorKind::InvalidData, "a usage duration overflowed"))?;
    *total = sum;
    Ok(())
}
