//! The route that founds an issued wall.

use crate::act_answer::FoundingAnswer;
use crate::front::Front;
use crate::reply::Reply;
use base::id::Uuid;
use contract::refusal::{Answered, Refusal};
use contract::wire;
use serde_json::json;

impl Front {
    /// `POST /v1/walls/{wall}/founding`: the wall founded with its first key and its founding act, its writer held open. A contract 13
    /// body names the environment its wall was issued in, checked against the wall's issue on the platform wall (`issued_in`), so a pause or
    /// a restart of the front between the issue and the founding loses nothing (defect 100). A contract 12 body names none: its wall is
    /// founded in the environment its issue states, and one issued before an issue was an act is refused, as no record names its own.
    pub(crate) async fn found(&self, wall: Uuid, asked: wire::FoundingAsked) -> Result<Reply, Refusal> {
        let (founding, named) = asked.into_parts();
        match named {
            wire::Named::Issued(environment) => self.issued_in(wall, environment).await?,
            wire::Named::Unnamed => {}
        }
        let key = founding.key_id();
        let founded = self.founded(wall, founding).await?;
        let answer = FoundingAnswer::of(&founded.outcome, founded.environment.key_name(key)?);
        Ok(Reply { answered: Answered::of_outcome(&founded.outcome), body: json!(answer) })
    }
}
