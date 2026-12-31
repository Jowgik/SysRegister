//! The determinism check of a record.

use crate::command::Sent;
use crate::recorded::fault::Fault;
use crate::recorded::{Act, Difference, Entry, Finding, Record};
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Clock;
use base::id::Uuid;
use base::mark::Read;
use std::collections::{BTreeMap, BTreeSet};
use trigger::key::{KeyEndRow, KeyRow};

/// The key rows of one act (`Record::keyed_by`).
#[derive(Debug)]
pub struct KeyedBy<'r> {
    /// The keys it began.
    begun: Vec<&'r KeyRow<Read>>,
    /// The keys it ended.
    ended: Vec<&'r KeyEndRow<Read>>,
}

impl Record {
    /// Whether two sets of rows are the same rows, in whatever order the store gave them.
    fn alike<T: PartialEq>(stored: &[&T], made: &[&T]) -> bool {
        stored.len() == made.len() && stored.iter().all(|row| made.contains(row))
    }

    /// The keys the act `tx` began and the ends it made: what the act's command makes of the origin's keys.
    fn keyed_by(&self, tx: Uuid) -> KeyedBy<'_> {
        KeyedBy { begun: self.keys.iter().filter(|row| row.tx() == tx).collect(), ended: self.ends.iter().filter(|row| row.tx() == tx).collect() }
    }

    /// The determinism check: every stored command is run again, in sequence, on the engine `rerun`, a fresh database under the
    /// same wall keys, at the time its act recorded, and what it makes is compared with what is stored: the block's head, the
    /// tree's path, each version's leaf, and the units a refusal names with the head of the block that seals them in the wall's log. The wall is founded again on `rerun` by its first stored command and its first key.
    /// A difference is a finding with its act; a command that cannot be read back, or has none stored, is one too, and the run
    /// ends there, since what follows depended on it. Nothing stored is written.
    ///
    /// # Errors
    /// `KeysChanged` when a key began or ended by the act of no command of the record, or the wall's founding act began none, which no
    /// command made, or when the keys the re-run's commands began and ended are not the stored ones; the engine's refusal of the
    /// re-run; the database's. A key a command began or ended is made again by that command.
    pub async fn check(&self, rerun: &Walls) -> Result<Vec<Finding>, Refusal> {
        let Some((start, after)) = self.acts.split_first() else {
            return if self.keys.is_empty() && self.ends.is_empty() { Ok(Vec::new()) } else { Err(Fault::KeysChanged.into()) };
        };
        let acted: BTreeSet<Uuid> = self.acts.iter().map(Act::id).collect();
        let by_no_act = self.keys.iter().any(|row| !acted.contains(&row.tx())) || self.ends.iter().any(|row| !acted.contains(&row.tx()));
        // The key row of the wall's first act, taken in one pass: no finder stands in the engine's src (ban 19), and clippy's
        // filter_next refuses filter(..).next(), so the pass is written out.
        let mut first = None;
        if !by_no_act {
            for row in &self.keys {
                if row.tx() == start.id() {
                    first = Some(row);
                    break;
                }
            }
        }
        let Some(first) = first else {
            return Err(Fault::KeysChanged.into());
        };
        let mut found = Vec::new();
        let mut commands: Vec<Sent> = Vec::with_capacity(self.acts.len());
        for act in &self.acts {
            match act.sent() {
                // A command signed over a body stores the ids its parse issued, the transaction's first: a body that, parsed again with
                // them, would make another transaction than the act it is stored with is a finding of that act.
                Ok(command) => match (command.issued().first(), &act.entry) {
                    (Some(issued), Entry::Act(header, _kept)) if *issued != header.id() => {
                        found.push(act.finding(Difference::Unreadable(Fault::TransactionDiffers.into())));
                        return Ok(found);
                    }
                    (Some(_) | None, Entry::Act(..) | Entry::Repeat(..)) => commands.push(command),
                },
                Err(unkept) => {
                    found.push(act.finding(unkept.into()));
                    return Ok(found);
                }
            }
        }
        let clock = Clock::Replay(self.acts.iter().map(Act::outcome).collect());
        let mut each = commands.into_iter();
        let Some(founding) = each.next() else {
            return Ok(found);
        };
        let Entry::Act(founding_header, _kept) = &start.entry else {
            found.push(start.finding(Difference::NoAct));
            return Ok(found);
        };
        // The founding act is a command made in Rust (`Walls::found`): a record whose first command is a written body is a finding.
        let founding = match founding {
            Sent::Made(command) => *command,
            Sent::Written(_body) => {
                found.push(start.finding(Difference::Unreadable(Fault::FoundingWritten.into())));
                return Ok(found);
            }
        };
        let (writer, founded) = rerun.refound(founding_header, clock, first.public().clone(), founding).await?;
        let mut answers = vec![founded];
        // The commands after the founding act, given to the writer batch by batch as they were sealed, so each block is sealed
        // under the root it was (design.md section 8: "one root per batch").
        for run in Self::runs(after) {
            let together: Vec<Sent> = each.by_ref().take(run.len()).collect();
            answers.extend(writer.apply_together(together).await?);
        }
        let made = Self::read(rerun, &writer).await?;
        let mut keys_made_again = true;
        for (at, act) in self.acts.iter().enumerate() {
            let Some(again) = made.acts.get(at) else {
                found.push(act.finding(match answers.get(at) {
                    Some(answered) => Difference::Answered(answered.clone()),
                    None => Difference::NoAct,
                }));
                continue;
            };
            if act.head != again.head {
                found.push(act.finding(Difference::Block { stored: act.head, made: again.head }));
            }
            if act.path != again.path {
                found.push(act.finding(Difference::Path { stored: act.path.clone(), made: again.path.clone() }));
            }
            found.extend(act.units_differ(again)?.into_iter().map(|difference| act.finding(difference)));
            let (stored_by, made_by) =(self.keyed_by(act.id()), made.keyed_by(again.id()));
            keys_made_again = keys_made_again && Self::alike(&stored_by.begun, &made_by.begun) && Self::alike(&stored_by.ended, &made_by.ended);
            // Keyed by unit: the leaf of the first version the re-run made of each unit.
            let mut remade: BTreeMap<Uuid, [u8; 32]> = BTreeMap::new();
            for other in &again.versions {
                let _first = remade.entry(other.unit()).or_insert_with(|| other.leaf());
            }
            for row in &act.versions {
                match remade.get(&row.unit()) {
                    Some(made) if *made == row.leaf() => {}
                    Some(made) => found.push(act.finding(Difference::Version { unit: row.unit(), stored: row.leaf(), made: *made })),
                    None => found.push(act.finding(Difference::VersionMissing { unit: row.unit(), stored: row.leaf() })),
                }
            }
        }
        let _applied = writer.close().await?;
        // The keys the commands began and ended are the keys the record holds: the findings above name a difference by its act, and a
        // difference in the keys alone is the record the commands do not make again (`KeysChanged`).
        if keys_made_again || !found.is_empty() { Ok(found) } else { Err(Fault::KeysChanged.into()) }
    }
}
