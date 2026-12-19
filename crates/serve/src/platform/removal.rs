//! The removal of a member from a product.

use super::order_bodies::RemovedAnswer;
use super::sandbox_held::{SandboxHeld, SandboxStanding};
use super::standing::Standing;
use super::standings::stand;
use crate::keeper::Keeper;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::State;
use engine::command::Changing;
use serde_json::json;

impl Front {
    /// `POST /v1/platform/products/{product}/members/{member}/remove`: the developer `member` removed from the product on the order of its
    /// organization's owner. A member is the developer of a sandbox of the product, so the removal is one act of the operator that moves
    /// each of their sandboxes to removed and names the owner; after it every write to those walls is refused. Then each key the front made
    /// for the member is ended on the project wall, with every key begun there by it (`begun_ended`), and every key of their sandbox
    /// walls, so none of them proves anything again (JG409). The
    /// walls stay, readable to the operator. The acts and every other member are untouched, and a member who joins again founds a new
    /// sandbox.
    ///
    /// Before any act the owner is proven and the front's own key is read on each wall, so a member whose sandbox wall their own key
    /// founded is refused and nothing changes, as a delete is (founder, 2026-12-15: "A."). The developer who holds the product's keys is
    /// not removed. A member removed already is answered the same, and a removal that stopped before its keys were ended is finished by
    /// the same order.
    pub(crate) async fn remove_member(&self, product: Uuid, member: Uuid, developer: Uuid) -> Result<Reply, Refusal> {
        self.started_developer(developer).await?;
        let mut standings = self.carried.write().await;
        match self.owned_product(product, developer).await?.standing {
            Standing::Active | Standing::Stopped => {}
            Standing::Closing | Standing::Closed => return Err(Refusal::ProductNotActive),
        }
        let mut theirs = self.sandboxes(product).await?;
        theirs.retain(|sandbox| sandbox.developer == member);
        if theirs.is_empty() {
            return Err(Refusal::MemberUnknown);
        }
        let keeper = self.keeper_of(product).await?;
        if keeper.as_ref().map(Keeper::holder) == Some(member) {
            return Err(Refusal::MemberHoldsKeys);
        }
        let walls: Vec<Uuid> = theirs.iter().map(SandboxHeld::wall).collect();
        let seated = self.closing(keeper, &walls).await?;
        let mut command = self.platform.command(&format!("removes the developer {member} from the product on the order of its organization's owner, the developer {developer}"))?;
        let mut standing = 0_usize;
        for sandbox in &theirs {
            match sandbox.standing {
                SandboxStanding::Joined => {
                    command = command.changing(Changing::new(sandbox.unit).stating(State::Removed.stated()?));
                    standing = standing.saturating_add(1);
                }
                SandboxStanding::Removed => {}
            }
        }
        if standing > 0 {
            let opened = self.opened(self.platform.wall()).await?;
            let _removed = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        stand(&mut standings, &walls, Standing::Closed);
        self.begun_ended(&seated).await?;
        self.keys_closed(&seated).await?;
        Ok(Reply::ok(json!(RemovedAnswer { product: product.to_string(), developer: member.to_string(), state: String::from(State::Removed.text()) })))
    }
}
