//! The proof that a developer owns an organization.

use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::attributes::MEMBERS;
use contract::refusal::Refusal;
use contract::state::{STATE, State};
use engine::read::Read;
use node::change::{Change, Step};
use node::member::Atom;
use store::node::change::Column as ChangeColumn;
use store::stored::Cell;

impl Front {
    /// `developer` owns `organization`: their state is owner, and their latest change in the organization's membership node joins it.
    ///
    /// # Errors
    /// `ProductNotOwned` otherwise; the refusals of reading the platform wall.
    pub(super) async fn owner_proven(&self, organization: Uuid, developer: Uuid) -> Result<(), Refusal> {
        if self.platform_facts(developer).await?.get(&STATE) != Some(&State::Owner.value()?) {
            return Err(Refusal::ProductNotOwned);
        }
        let node = Stated::of(&self.platform_facts(organization).await?, MEMBERS).id()?.ok_or(Refusal::ProductNotOwned)?;
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<Change<Marked>>::of()?.equals(ChangeColumn::Node, Cell::Id(node)).equals(ChangeColumn::Reference(Atom::Record), Cell::Id(developer));
        let changes: Vec<Change<Marked>> = self.live.select(&opened.writer, &asked).await?;
        match changes.iter().max_by_key(|change| change.sequence()).map(Change::step) {
            Some(Step::Join) => Ok(()),
            Some(Step::Leave) | None => Err(Refusal::ProductNotOwned),
        }
    }
}
