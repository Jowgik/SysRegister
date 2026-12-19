//! The route that lists a wall's deploys.

use super::answers::{CarriedAnswer, DeployRowAnswer, DeploysAnswer};
use super::carrying::Carrying;
use crate::{Came, Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::cause::Cause;
use engine::read::Read;
use engine::recorded::{Entry, Record};
use serde_json::json;
use std::collections::BTreeMap;
use store::stored::Cell;
use transaction::Header;
use transaction::outcome::Outcome;
use trigger::claim::Received;
use trigger::source::Source;

impl Front {
    /// `GET /v1/walls/{wall}/deploys`: the wall's acts that carry a kind version, in sealed order, each with its time, its agent, its key,
    /// the version and its outcome, read from the wall's record (`Record::read`) and the acts' triggers.
    pub(crate) async fn deploys(&self, wall: Uuid, received: Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        let walls = self.walls(&opened.environment);
        let record = Record::read(walls, &opened.writer).await?;
        let mut listed: Vec<(Header<Cause, Marked>, Carrying)> = Vec::new();
        for act in record.acts() {
            match act.entry() {
                Entry::Act(header, _kept) => {
                    if let Some(carrying) = Carrying::of(act.carriage(wall).map_err(engine::refusal::Refusal::from)?) {
                        listed.push((header.clone(), carrying));
                    }
                }
                // A repeat repeats a first refusal the list holds already, under that act's transaction.
                Entry::Repeat(_row, _cause) => {}
            }
        }
        let mut triggers: BTreeMap<Uuid, trigger::Row<'static, Marked>> = BTreeMap::new();
        if !listed.is_empty() {
            let asked = Read::<trigger::Row<'static, Marked>>::of()?.among(store::trigger::Column::Id, listed.iter().map(|(header, _version)| Cell::Id(header.trigger())).collect());
            for row in walls.select(&opened.writer, &asked).await? {
                let _earlier = triggers.insert(row.id(), row);
            }
        }
        let mut deploys = Vec::with_capacity(listed.len());
        for (header, carrying) in listed {
            let carried = match carrying {
                Carrying::Read { step, kind, version } => Some(CarriedAnswer { act: String::from(step.word()), kind, version }),
                Carrying::Unread => None,
            };
            // Every act's trigger is stored with it, refused acts too: an act with none is the record's fault, refused, never listed blank.
            let trigger = triggers.get(&header.trigger()).ok_or(Refusal::TransactionUnknown)?;
            let key = match trigger.source() {
                Source::Signed(proof) => Some(proof.key().to_string()),
                Source::Caused(_caused) => None,
            };
            let (outcome, code) = match header.outcome() {
                Outcome::Applied => (Came::Applied, None),
                Outcome::Refused(cause) => (Came::Refused, Some(String::from(cause.code()))),
            };
            deploys.push(DeployRowAnswer {
                transaction: header.id().to_string(),
                at: contract::answer::utc_text(header.time())?,
                agent: trigger.claim().agent().to_string(),
                key,
                carried,
                outcome: String::from(outcome.word()),
                code,
            });
        }
        Ok(Reply::ok(json!(DeploysAnswer { wall: wall.to_string(), deploys })))
    }
}
