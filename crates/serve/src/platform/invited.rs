//! The start of a developer who was invited to an organization.

use super::invitation::Invitation;
use super::invited_bodies::InvitedAnswer;
use super::invited_held::InvitedHeld;
use super::signup::Carrying;
use super::stated::Stated;
use super::text::text;
use crate::{Front, Reply};
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::attributes::{ACCOUNT, MEMBERS};
use contract::refusal::Refusal;
use contract::state::{STATE, State};
use contract::wire::Issue;
use engine::command::{FactAsk, Starting};
use engine::read::Read;
use node::change::{Change, Step};
use node::link::Named;
use node::member::Atom;
use record::fact::Stance;
use serde_json::json;
use store::node::change::Column as ChangeColumn;
use store::stored::Cell;

impl Front {
    /// `POST /v1/platform/organizations/{organization}/developers`: a person invited to `organization` started as a developer who joins its
    /// membership, with no organization of their own (founder, 2026-12-17: "yes." to "Should a brand-new signup who has an invitation be
    /// able to join without creating an organization first?"). Their state is developer, which is also their role in the membership, so
    /// they own nothing: every order of an owner is refused to them (`owner_proven`).
    ///
    /// One act holds one operation (design.md 4.2), so the start and the join are two. Under an id the platform wall issued, the same
    /// request finishes what a stopped one left and is answered the same. An id held by another account, by an owner, or by a member of
    /// another organization is `CarriedIdsTaken`, before any act. The whole is one critical section of this front, as `start_carried` is.
    pub(crate) async fn start_invited(&self, organization: Uuid, invited: Invitation) -> Result<Reply, Refusal> {
        let _alone = self.carried.write().await;
        let platform = &self.platform;
        let members = Stated::of(&self.platform_facts(organization).await?, MEMBERS).id()?.ok_or(Refusal::OrganizationUnknown)?;
        let account = text(&invited.account)?;
        let (developer, held) = match invited.developer {
            Issue::Here => (id::issue(), InvitedHeld::Nothing),
            Issue::Carried(developer) => (developer, self.held_of_invited(developer, members, &account).await?),
        };
        let opened = self.opened(platform.wall()).await?;
        match held {
            InvitedHeld::Nothing => {
                let started = Starting::of_version_as(&platform.kinds.developer, developer)?.stating(State::Developer.stated()?).stating(FactAsk::new(ACCOUNT, account, Stance::Assert));
                let _started = Refusal::applied(&opened.writer.apply(platform.command("starts an invited developer")?.starting(started)).await?)?;
            }
            InvitedHeld::Started | InvitedHeld::Joined => {}
        }
        match held {
            InvitedHeld::Nothing | InvitedHeld::Started => {
                let (member, node) = (Named::unit(&developer.to_string())?, Named::node(&members.to_string())?);
                let _joined = Refusal::applied(&opened.writer.apply(platform.command(&format!("an invited developer joins the organization {organization}"))?.joining(&member, &node)).await?)?;
            }
            InvitedHeld::Joined => {}
        }
        Ok(Reply::ok(json!(InvitedAnswer { developer: developer.to_string(), organization: organization.to_string(), membership: members.to_string() })))
    }

    /// What the platform wall holds of the developer `developer`, invited under `account` to the organization whose membership node is
    /// `members`.
    ///
    /// # Errors
    /// `CarriedIdsTaken` for an id of another account or of another kind's unit, of an owner, or of a member of another organization; the
    /// refusals of reading the platform wall.
    async fn held_of_invited(&self, developer: Uuid, members: Uuid, account: &FactValue) -> Result<InvitedHeld, Refusal> {
        let facts = self.platform_facts(developer).await?;
        match Self::held_as(&facts, ACCOUNT, account)? {
            Carrying::Free => return Ok(InvitedHeld::Nothing),
            Carrying::Held => {}
        }
        if facts.get(&STATE) != Some(&State::Developer.value()?) {
            return Err(Refusal::CarriedIdsTaken);
        }
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<Change<Marked>>::of()?.equals(ChangeColumn::Reference(Atom::Record), Cell::Id(developer));
        let changes: Vec<Change<Marked>> = self.live.select(&opened.writer, &asked).await?;
        if changes.iter().any(|change| change.node() != members) {
            return Err(Refusal::CarriedIdsTaken);
        }
        Ok(match changes.iter().max_by_key(|change| change.sequence()).map(Change::step) {
            Some(Step::Join) => InvitedHeld::Joined,
            Some(Step::Leave) | None => InvitedHeld::Started,
        })
    }
}
