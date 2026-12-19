//! The route that reads a page of a wall's grants.

use super::answers::{GrantAnswer, GrantsAnswer};
use crate::page_asked::PageAsked;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/grants`: one page of the wall's grants, each with its operation and its scope as words.
    ///
    /// # Errors
    /// The node unit's `NotGranted` for a reader whose grant does not reach the whole wall: a grant is of the wall's agents, and no unit
    /// such a reader owns; the page's refusals; the refusals of the reads.
    pub(crate) async fn grants_page(&self, wall: Uuid, received: Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _whole = self.proven_whole(&opened, &received).await?;
        let page = PageAsked::parse(query)?;
        let wanted = u64::try_from(page.wanted()?).map_err(|_outside| Refusal::QueryLimitOutside)?;
        let read = self.walls(&opened.environment).grants_page(&opened.writer, page.node()?, wanted).await?;
        let (rows, next) = page.cut(read, |row| row.node().to_string());
        Ok(Reply::ok(json!(GrantsAnswer { wall: wall.to_string(), grants: rows.iter().map(GrantAnswer::of).collect(), next })))
    }
}
