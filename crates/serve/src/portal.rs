//! A portal request's proof, proven on the platform wall.

use crate::front::Front;
use contract::refusal::Refusal;

impl Front {
    pub(crate) async fn portal_proven(&self, received: &trigger::claim::Received) -> Result<(), Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let _reader = self.proven(&opened, received, &action::operation::Operation::Read).await?;
        Ok(())
    }
}
