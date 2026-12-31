//! The route that lists a wall's deploys.

use super::answers::{CarriedAnswer, DeployRowAnswer, DeploysAnswer, RetiredAnswer};
use super::carrying::Carrying;
use crate::ops::SaidWords;
use crate::{Came, Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::updates::UpdateAnswer;
use engine::cause::Cause;
use engine::kind_rules::updates::{Changes, Update, Updated};
use engine::read::Read;
use engine::recorded::{Entry, Record};
use serde_json::json;
use std::collections::BTreeMap;
use store::stored::Cell;
use transaction::Header;
use transaction::outcome::Outcome;
use trigger::claim::Received;
use trigger::source::Source;

/// One act of the list: its transaction, the version it carries, none for an act that only takes a step of a kind's end, and its updates.
#[derive(Debug)]
pub struct Listed {
    header: Header<Cause, Marked>,
    carrying: Option<Carrying>,
    updates: Vec<UpdateAnswer>,
}

impl Front {
    /// `GET /v1/walls/{wall}/deploys`: the wall's acts that carry a kind version or take a step of a kind's end, in sealed order, each with
    /// its time, its agent, its key, its updates and its outcome, read from the wall's record (`Record::read`) and the acts' triggers; and the
    /// kinds that retired. The front's time says only which ends have come.
    pub(crate) async fn deploys(&self, wall: Uuid, received: &Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let walls = self.walls(&opened.environment);
        let record = Record::read(walls, &opened.writer).await?;
        let mut listed: Vec<Listed> = Vec::new();
        // The last step of each kind's end an applied act took, with the act.
        let mut ended: BTreeMap<String, (Uuid, Update)> = BTreeMap::new();
        for act in record.acts() {
            match act.entry() {
                Entry::Act(header, _kept) => {
                    let carrying = Carrying::of(act.carriage(wall).map_err(engine::refusal::Refusal::from)?);
                    let made = act.updates(wall).map_err(engine::refusal::Refusal::from)?;
                    if let (Outcome::Applied, Updated::Read(each)) = (header.outcome(), &made) {
                        for update in each {
                            match update.changes() {
                                Changes::End(_ends) => {
                                    let _earlier = ended.insert(String::from(update.kind()), (header.id(), update.clone()));
                                }
                                Changes::Version(_version, _restores) => {}
                            }
                        }
                    }
                    let updates = UpdateAnswer::each(&made);
                    if carrying.is_some() || !updates.is_empty() {
                        listed.push(Listed { header: header.clone(), carrying, updates });
                    }
                }
                // A repeat repeats a first refusal the list holds already, under that act's transaction.
                Entry::Repeat(_row, _cause, _history) => {}
            }
        }
        let mut triggers: BTreeMap<Uuid, trigger::Row<'static, Marked>> = BTreeMap::new();
        if !listed.is_empty() {
            let asked = Read::<trigger::Row<'static, Marked>>::of()?.among(store::trigger::Column::Id, listed.iter().map(|act| Cell::Id(act.header.trigger())).collect());
            for row in walls.select(&opened.writer, &asked).await? {
                let _earlier = triggers.insert(row.id(), row);
            }
        }
        let mut deploys = Vec::with_capacity(listed.len());
        for Listed { header, carrying, updates } in listed {
            let carried = match carrying {
                Some(Carrying::Read { step, kind, version }) => Some(CarriedAnswer { act: String::from(step.word()), kind, version }),
                Some(Carrying::Unread) | None => None,
            };
            // Every act's trigger is stored with it, refused acts too: an act with none is the record's fault, refused, never listed blank.
            let trigger = triggers.get(&header.trigger()).ok_or(Refusal::TransactionUnknown)?;
            let key = match trigger.source() {
                Source::Signed(proof) => Some(proof.key().to_string()),
                Source::Caused(_caused) => None,
            };
            let (outcome, code, SaidWords { says, next }) = match header.outcome() {
                Outcome::Applied => (Came::Applied, None, SaidWords::none()),
                Outcome::Refused(cause) => (Came::Refused, Some(String::from(cause.code())), SaidWords::of(&cause.words())),
            };
            deploys.push(DeployRowAnswer {
                transaction: header.id().to_string(),
                at: contract::answer::utc_text(header.time())?,
                agent: trigger.claim().agent().to_string(),
                key,
                carried,
                updates,
                outcome: String::from(outcome.word()),
                code,
                says,
                next,
            });
        }
        let (kinds, now) = (opened.writer.kinds().await?, crate::now_micros()?);
        let retired = ended
            .iter()
            .filter_map(|(kind, (transaction, last))| last.retired(&kinds.life(kind, now)).map(|update| RetiredAnswer { transaction: transaction.to_string(), update: UpdateAnswer::of(&update) }))
            .collect();
        Ok(Reply::ok(json!(DeploysAnswer { wall: wall.to_string(), deploys, retired })))
    }
}
