//! The route that reads a wall's kinds.

use super::engine_rule::engine_rule;
use crate::kinds::{KindAnswer, KindsAnswer, Naming};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Read as SignedRead;
use engine::kind_rules::kinds::{HeldKind, WallKinds};
use serde_json::json;

impl Front {
    /// `GET /v1/walls/{wall}/kinds`: each kind of the wall at the version in force, with the transaction of the act that carried it, read
    /// from the wall's carried versions as the writer rebuilds them.
    pub(crate) async fn kinds(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, read.received()).await?.scope(Vec::new()).await?;
        let carriages = self.carriages(&opened).await?;
        let in_force = WallKinds::restored(wall, &carriages.declarations).map_err(engine_rule)?;
        let (declared, labels) = (self.standing(&opened).await?, self.labels(&opened).await?);
        let mut kinds = Vec::new();
        for name in carriages.names() {
            let held = in_force.in_force(name).ok_or(Refusal::KindUnknown)?;
            let (transaction, act) = carriages.ways.get(&(String::from(name), held.version())).ok_or(Refusal::KindUnknown)?.clone();
            kinds.push(KindAnswer::of(held, transaction, act, Naming::of(&declared, &labels))?);
        }
        Ok(Reply::ok(json!(KindsAnswer { wall: wall.to_string(), kinds })))
    }
}
