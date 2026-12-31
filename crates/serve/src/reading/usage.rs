//! The route that reads a wall's usage.

use crate::{Front, Reply, usage_store};
use base::id::Uuid;
use contract::answer::UsageAnswer;
use contract::refusal::Refusal;
use contract::service::Refusal as ServiceRefusal;
use contract::usage::Ledger;
use contract::wire::Read as SignedRead;
use serde_json::json;

impl Front {
    /// `GET /v1/walls/{wall}/usage`: the wall's usage in its current UTC calendar month: its database size measured now, and the meters
    /// folded from the usage rows its environment's database keeps, its own and those that count its whole product (`usage_store`). A
    /// meter with no row is unknown, never zero (ADR 0008), and so is every counted meter of a wall of no product. Its
    /// `monthlyActiveUsers` is read from the record for the wall's product (`Front::monthly_active`), and stays unknown for a wall of no
    /// product.
    pub(crate) async fn usage(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, read.received(), &action::operation::Operation::Read).await?.scope(Vec::new()).await?;
        let database_bytes = self.walls(&opened.environment).measure().await?;
        let now = crate::now_micros()?;
        let (start, end) = contract::answer::month_bounds(now)?;
        let answer = match self.product_of(wall).await? {
            Some(product) => {
                let lines = usage_store::lines(self.usage_rows(&opened.environment), product, wall).await?;
                let folded = Ledger::fold_lines(&lines, start, end).map_err(|failed| ServiceRefusal::FileUnread(failed.kind()))?;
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
