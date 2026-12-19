//! The route that counts a wall's units by kind.

use crate::acts_page::pairs;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::units::{KindCountAnswer, UnitCountsAnswer};
use contract::wire;
use serde_json::json;
use trigger::claim::Received;

/// The kind a count names, when it names one: `kind={name}`, or nothing for every kind.
fn counted_kind(text: Option<&str>) -> Result<Option<String>, Refusal> {
    let mut kind = None;
    for (key, value) in pairs(text)? {
        if key == contract::wire::KIND {
            kind = Some(value);
        } else {
            return Err(Refusal::QueryValueWrong);
        }
    }
    Ok(kind)
}

impl Front {
    /// `GET /v1/walls/{wall}/units/count`: how many units of each kind the read grant reaches, from the writer's memory.
    pub(crate) async fn units_count(&self, wall: Uuid, received: Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, &received).await?;
        let named = counted_kind(query)?;
        let counts = reader.unit_counts().await?;
        // A kind is listed when the read grant reaches at least one of its units; a kind no act of the wall carried is unknown.
        let held: Vec<(String, usize)> = match named {
            Some(kind) => {
                let _version = self.carriages(&opened).await?.in_force(wall)?.in_force(&kind).ok_or(Refusal::KindUnknown)?;
                counts.into_iter().filter(|(counted, _units)| *counted == kind).collect()
            }
            None => counts.into_iter().collect(),
        };
        let mut total = 0_usize;
        let mut kinds = Vec::with_capacity(held.len());
        for (kind, units) in held {
            total = total.checked_add(units).ok_or_else(|| Refusal::from(engine::refusal::Refusal::from(seal::refusal::Refusal::CountBeyondRange)))?;
            kinds.push(KindCountAnswer { kind, units: wire::counted(units)? });
        }
        Ok(Reply::ok(json!(UnitCountsAnswer { kinds, total: wire::counted(total)? })))
    }
}
