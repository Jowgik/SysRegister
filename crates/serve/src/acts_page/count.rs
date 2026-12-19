//! The route that counts a window's acts.

use super::window::Window;
use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::acts::{ActsCountAnswer, CodeCountAnswer};
use contract::refusal::Refusal;
use contract::wire;
use engine::cause::Cause;
use engine::read::Read;
use serde_json::json;
use store::stored::Cell;
use transaction::Header;
use transaction::outcome::Outcome;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/acts/count`: how many acts of the window were accepted and refused, and the refused by code.
    pub(crate) async fn acts_count(&self, wall: Uuid, received: Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        let window = Window::parse(query)?;
        let (after, before) = window.around()?;
        let held = Read::<Header<Cause, Marked>>::of()?.above(store::transaction::Column::Time, Cell::Time(after)).below(store::transaction::Column::Time, Cell::Time(before));
        let headers: Vec<Header<Cause, Marked>> = self.walls(&opened.environment).select(&opened.writer, &held).await?;
        let mut refusals: Vec<String> = Vec::new();
        for header in &headers {
            match header.outcome() {
                Outcome::Applied => {}
                Outcome::Refused(cause) => refusals.push(String::from(cause.code())),
            }
        }
        refusals.sort_unstable();
        let accepted = headers.len().checked_sub(refusals.len()).ok_or(Refusal::TransactionUnknown)?;
        let mut codes = Vec::new();
        for run in refusals.chunk_by(|earlier, later| earlier == later) {
            let code = run.first().ok_or(Refusal::TransactionUnknown)?.clone();
            codes.push(CodeCountAnswer { code, acts: wire::counted(run.len())? });
        }
        let answer = ActsCountAnswer {
            from: contract::answer::utc_text(window.from)?,
            to: contract::answer::utc_text(window.to)?,
            accepted: wire::counted(accepted)?,
            refused: wire::counted(refusals.len())?,
            codes,
        };
        Ok(Reply::ok(json!(answer)))
    }
}
