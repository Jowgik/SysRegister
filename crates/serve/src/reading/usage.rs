//! The route that reads a wall's usage.

use crate::{Front, Reply};
use base::id::Uuid;
use contract::answer::UsageAnswer;
use contract::refusal::Refusal;
use contract::service::Refusal as ServiceRefusal;
use contract::wire::Read as SignedRead;
use serde_json::json;

impl Front {
    /// `GET /v1/walls/{wall}/usage`: the wall's usage in its current UTC calendar month: its database size measured now, and
    /// when the product's folder is set (`SREG_PRODUCT_DIR`), the meters folded from its usage ledger for the current UTC
    /// month; without the folder every counter is unknown, never zero (ADR 0008). Its `monthlyActiveUsers` is read from the record for
    /// the wall's product (`Front::monthly_active`), and stays unknown for a wall of no product.
    pub(crate) async fn usage(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, read.received()).await?.scope(Vec::new()).await?;
        let database_bytes = self.walls(&opened.environment).measure().await?;
        let now = crate::now_micros()?;
        let (start, end) = contract::answer::month_bounds(now)?;
        let answer = match &self.product_dir {
            Some(dir) => {
                let folded = contract::usage::Ledger::at(dir.join("usage"))
                    .fold(start, end)
                    .map_err(|failed| ServiceRefusal::FileUnread(failed.kind()))?;
                UsageAnswer::with_folded(database_bytes, &folded, now)?
            }
            None => UsageAnswer::of(database_bytes, now)?,
        };
        let answer = match self.monthly_active(wall, start, end).await? {
            Some(active) => answer.with_monthly_active_users(active.count()?),
            None => answer,
        };
        Ok(Reply::ok(json!(answer)))
    }
}
