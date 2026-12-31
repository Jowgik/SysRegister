//! The route that reads the facts a unit holds now.

use crate::front::Front;
use crate::reply::Reply;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Read as SignedRead};
use serde_json::{Value, json};

impl Front {
    /// `POST /v1/walls/{wall}/reads`: the facts a unit holds now.
    pub(crate) async fn facts(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let scope = self.proven(&opened, read.received(), &action::operation::Operation::Read).await?.scope(vec![read.target()]).await?;
        let rows: Vec<_> = self.walls(&opened.environment).current_facts(&opened.writer, read.target()).await?.into_iter().filter(|row| scope.reads(row.attribute(), read.target())).collect();
        let facts: Vec<Value> = rows
            .iter()
            .map(|row| {
                json!({
                    "attribute": row.attribute().to_string(),
                    "type": row.value().fact_type().number(),
                    "value": wire::base64(&row.value().encode()),
                    "stance": row.stance().number(),
                    "transaction": row.tx().to_string(),
                })
            })
            .collect();
        Ok(Reply::ok(json!({"unit": read.target().to_string(), "facts": facts})))
    }
}
