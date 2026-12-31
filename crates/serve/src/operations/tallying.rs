//! The counting of one wall's acts over a window, from its record.

use super::tally::Tally;
use crate::{Front, Opened};
use base::id::Uuid;
use base::limits::OPERATIONS_ACTS_PER_READ;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::cause::Cause;
use engine::read::Read;
use std::collections::BTreeMap;
use store::stored::Cell;
use transaction::Header;
use transaction::outcome::Outcome;

/// The instants strictly between two, in microseconds.
#[derive(Debug, Clone)]
pub struct Span {
    after: i64,
    before: i64,
}

impl Span {
    /// The span cut in two that share no instant and leave none out, or none when it holds one instant or fewer.
    fn halves(&self) -> Option<(Self, Self)> {
        let middle = self.before.checked_sub(self.after)?.checked_div(2)?.checked_add(self.after)?;
        let past = middle.checked_add(1)?;
        (middle > self.after && past < self.before).then_some((Self { after: self.after, before: past }, Self { after: middle, before: self.before }))
    }
}

impl Front {
    /// The acts of the wall `opened` whose time is past `after` and before `before`, counted from its transactions and their triggers, each
    /// row's tag checked (design.md E4). How many acts a span holds is asked first, to size the read alone: a span of more than
    /// `OPERATIONS_ACTS_PER_READ` is cut in two, so a wall of many acts is read in spans and a quiet one in one statement.
    ///
    /// # Errors
    /// The refusals of the reads; `TransactionUnknown` for an act whose trigger is not stored.
    pub(super) async fn tallied(&self, opened: &Opened, after: i64, before: i64) -> Result<Tally, Refusal> {
        let walls = self.walls(&opened.environment);
        let mut tally = Tally::none();
        let mut spans = vec![Span { after, before }];
        while let Some(span) = spans.pop() {
            let held = Read::<Header<Cause, Marked>>::of()?.above(store::transaction::Column::Time, Cell::Time(span.after)).below(store::transaction::Column::Time, Cell::Time(span.before));
            let acts = usize::try_from(walls.count(&opened.writer, &held).await?).map_err(|_below_zero| Refusal::from(engine::refusal::Refusal::ValueOutOfRange))?;
            if acts == 0 {
                continue;
            }
            if acts > OPERATIONS_ACTS_PER_READ && let Some((earlier, later)) = span.halves() {
                spans.extend([later, earlier]);
                continue;
            }
            let headers: Vec<Header<Cause, Marked>> = walls.select(&opened.writer, &held).await?;
            for some in headers.chunks(OPERATIONS_ACTS_PER_READ) {
                let named = Read::<trigger::Row<'static, Marked>>::of()?.among(store::trigger::Column::Id, some.iter().map(|header| Cell::Id(header.trigger())).collect());
                let triggers: Vec<trigger::Row<'static, Marked>> = walls.select(&opened.writer, &named).await?;
                let agents: BTreeMap<Uuid, Uuid> = triggers.iter().map(|row| (row.id(), row.claim().agent())).collect();
                for header in some {
                    let agent = *agents.get(&header.trigger()).ok_or(Refusal::TransactionUnknown)?;
                    match header.outcome() {
                        Outcome::Applied => tally.act(agent, None)?,
                        Outcome::Refused(cause) => tally.act(agent, Some(cause.code()))?,
                    }
                }
            }
        }
        Ok(tally)
    }
}

#[cfg(test)]
mod tests {
    use super::Span;
    use support::failure::{Failure, same};

    /// Every instant of a span is in exactly one of its halves, down to a span that holds one instant, which is not cut.
    #[test]
    fn correct_the_halves_of_a_span_hold_each_of_its_instants_once() -> Result<(), Failure> {
        for (after, before) in [(0_i64, 3_i64), (0, 4), (10, 21), (-5, 6)] {
            let Some((earlier, later)) = (Span { after, before }).halves() else {
                return Err(Failure::missing("cut of the span past and before", &(after, before)));
            };
            for instant in after..=before {
                let in_span = instant > after && instant < before;
                let first = instant > earlier.after && instant < earlier.before;
                let second = instant > later.after && instant < later.before;
                let at = (instant, after, before);
                same("an instant in one half, when its span holds it", &(first != second), &in_span).map_err(|failure| failure.within(&at))?;
                same("an instant in both halves", &(first && second), &false).map_err(|failure| failure.within(&at))?;
            }
        }
        for (after, before) in [(0_i64, 2_i64), (0, 1), (7, 7)] {
            same("a span of one instant or none is cut", &(Span { after, before }).halves().is_some(), &false).map_err(|failure| failure.within(&(after, before)))?;
        }
        Ok(())
    }
}
