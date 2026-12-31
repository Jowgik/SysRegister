//! The route that turns an act by names.

use super::act::NamedAct;
use super::act_bodies::NamedActAnswer;
use super::translating::Translating;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::names::Names;
use contract::refusal::Refusal;
use contract::wire::base64;
use engine::command::Written;
use serde_json::json;
use std::collections::BTreeSet;

impl Front {
    /// `POST /v1/walls/{wall}/acts/named`: the act body written with names, as the engine reads it, with the hash its claim signs.
    pub(crate) async fn named_act(&self, wall: Uuid, asked: NamedAct) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        // The body is translated from the wall's kinds and applied by no one here: the route reads. The act it is signed into is judged by the
        // writer when it is sent.
        let _reader = self.proven(&opened, &asked.received, &action::operation::Operation::Read).await?;
        let standing: BTreeSet<Uuid> = self.standing(&opened).await?.into_keys().collect();
        let kinds = self.carriages(&opened).await?.in_force(wall)?;
        let body = Translating { names: Names::of(asked.project), standing: &standing, kinds: &kinds }.body(&asked.text)?.to_string();
        let hash = Written::hash_of(body.as_bytes())?;
        Ok(Reply::ok(json!(NamedActAnswer { body, hash: base64(&hash) })))
    }
}
