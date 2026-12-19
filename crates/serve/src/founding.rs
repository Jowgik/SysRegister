//! The route that founds an issued wall.

use crate::front::Front;
use crate::reply::Reply;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;
use serde_json::Value;

impl Front {
    /// `POST /v1/walls/{wall}/founding`: the wall founded with its first key and its founding act, its writer held open. A contract 13
    /// body names the environment its wall was issued in, and the wall is taken up there from the key service, which holds the key only
    /// an issue makes (`issued_in`), so a pause or a restart of the front between the issue and the founding loses nothing (defect 100).
    /// A contract 12 body names none: its wall is founded only by the front that issued it, as before version 13.
    pub(crate) async fn found(&self, wall: Uuid, asked: wire::FoundingAsked) -> Result<Reply, Refusal> {
        let (founding, named) = asked.into_parts();
        match named {
            wire::Named::Issued(environment) => self.issued_in(wall, environment).await?,
            wire::Named::Unnamed => {}
        }
        let key = founding.key_id();
        let (outcome, environment) = self.founded(wall, founding).await?;
        let mut reply = Reply::of_outcome(&outcome);
        if let Value::Object(fields) = &mut reply.body {
            let _none = fields.insert(String::from("key"), Value::String(environment.key_name(key)?));
        }
        Ok(reply)
    }
}
