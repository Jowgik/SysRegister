//! The route that reads a kind's sealed declaring act.

use super::engine_rule::engine_rule;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::anchored::DeclaringAnswer;
use contract::refusal::Refusal;
use contract::wire::KindRead;
use engine::kind_rules::kinds::{HeldKind, WallKinds};
use serde_json::json;

impl Front {
    /// `GET /v1/walls/{wall}/kinds/{kind}/declaring`: the act of the wall that carried the kind's version in force, as the wall sealed
    /// it: the action, the block, the proof of the action's leaf and the sealer's signature (`Walls::declaring`).
    pub(crate) async fn kind_declaring(&self, wall: Uuid, asked: KindRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, asked.read().received(), &action::operation::Operation::Read).await?.scope(Vec::new()).await?;
        let carriages = self.carriages(&opened).await?;
        let in_force = WallKinds::restored(wall, &carriages.declarations).map_err(engine_rule)?;
        let held = in_force.in_force(asked.kind()).ok_or(Refusal::KindUnknown)?;
        let (transaction, _act) = carriages.ways.get(&(String::from(asked.kind()), held.version())).ok_or(Refusal::KindUnknown)?.clone();
        let declaring = self.walls(&opened.environment).declaring(&opened.writer, transaction).await?;
        Ok(Reply::ok(json!(DeclaringAnswer::of(wall, asked.kind(), held.version(), transaction, &declaring)?)))
    }
}
