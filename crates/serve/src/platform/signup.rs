//! The sign-up of a developer with their organization.

use super::stated::Stated;
use super::text::text;
use crate::{Front, Reply};
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::attributes::{ACCOUNT, MEMBERS, NAME};
use contract::refusal::Refusal;
use contract::state::{self, STATE, State};
use contract::wire;
use engine::command::{Changing, FactAsk, Starting};
use engine::read::Read;
use node::change::Change;
use node::fact::Ask;
use node::link::Beginning;
use node::member::Atom;
use record::fact::Stance;
use record::start::Under;
use serde_json::json;
use std::collections::BTreeMap;
use store::node::change::Column as ChangeColumn;
use store::stored::Cell;

impl Front {
    /// `POST /v1/platform/developer`: the developer, their organization and its membership node, the developer its owner.
    ///
    /// The ids are issued here, or carried: the platform wall of the control plane issued them, and this engine starts the developer and
    /// the organization under them (`start_carried`).
    pub(crate) async fn start_developer(&self, start: wire::Signup) -> Result<Reply, Refusal> {
        match start.ids() {
            wire::Ids::Issued => self.start_issued(&start).await,
            wire::Ids::Carried { developer, organization } => self.start_carried(&start, developer, organization).await,
        }
    }

    /// The developer and the organization under the ids this engine issues now.
    async fn start_issued(&self, start: &wire::Signup) -> Result<Reply, Refusal> {
        let platform = &self.platform;
        let opened = self.opened(platform.wall()).await?;
        let kinds = &platform.kinds;
        let developer = Starting::of_version(&kinds.developer)?.stating(State::Developer.stated()?).stating(FactAsk::new(ACCOUNT, text(start.account())?, Stance::Assert));
        let _started = Refusal::applied(&opened.writer.apply(platform.command("starts a developer")?.starting(developer.clone())).await?)?;
        let owner = Changing::new(developer.unit()).stating(State::Owner.stated()?);
        let _owner = Refusal::applied(&opened.writer.apply(platform.command("the developer owns their organization")?.changing(owner)).await?)?;
        // The membership's beginning is its own act, made first so the
        // organization's start can name its node.
        let beginning = platform.command("begins the organization's membership")?;
        let node = Beginning::by(platform.wall(), beginning.transaction(), 0, &developer, Under::of(kinds.membership.name(), kinds.membership.version())?)?
            .stating(Ask::Fact { attribute: STATE, value: State::Open.value()? });
        let organization = Starting::of_version(&kinds.organization)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(NAME, text(start.organization())?, Stance::Assert))
            .stating(FactAsk::new(MEMBERS, state::id(node.id())?, Stance::Assert));
        let _organized = Refusal::applied(&opened.writer.apply(platform.command("starts an organization")?.starting(organization.clone())).await?)?;
        let _membership = Refusal::applied(&opened.writer.apply(beginning.beginning(node.clone())).await?)?;
        Ok(Reply::ok(json!({"developer": developer.unit().to_string(), "organization": organization.unit().to_string(), "membership": node.id().to_string()})))
    }

    /// The developer, the organization and its membership under the ids `developer` and `organization`, which the platform wall of the
    /// control plane issued: what a stopped start left is finished, and the same ids are answered. A start is several acts (the developer
    /// unit, its owner state, the membership node, the organization), each made only when the platform wall does not hold it: the
    /// developer's account and the organization's name are compared before any act, and ids held under another account or name are
    /// refused `CarriedIdsTaken`, never overwritten. The node is begun before the organization names it, so the node a stopped start
    /// left is found by its member, the developer. The whole is one critical section of this front, so two requests for the same ids
    /// leave one developer, one organization and one membership.
    async fn start_carried(&self, start: &wire::Signup, developer: Uuid, organization: Uuid) -> Result<Reply, Refusal> {
        let _alone = self.carried.write().await;
        let platform = &self.platform;
        let opened = self.opened(platform.wall()).await?;
        let kinds = &platform.kinds;
        let (account, name) = (text(start.account())?, text(start.organization())?);
        let developer_facts = self.platform_facts(developer).await?;
        let organization_facts = self.platform_facts(organization).await?;
        let developer_held = Self::held_as(&developer_facts, ACCOUNT, &account)?;
        let organization_held = Self::held_as(&organization_facts, NAME, &name)?;
        // Every refusal is made before the first act: an organization held by another developer, and a node of the developer that
        // another organization names.
        if organization_held == Carrying::Held && developer_held == Carrying::Free {
            return Err(Refusal::CarriedIdsTaken);
        }
        let held_node = self.membership_of(developer, organization, &organization_held).await?;
        let started = Starting::of_version_as(&kinds.developer, developer)?.stating(State::Developer.stated()?).stating(FactAsk::new(ACCOUNT, account, Stance::Assert));
        if developer_held == Carrying::Free {
            let _started = Refusal::applied(&opened.writer.apply(platform.command("starts a developer")?.starting(started.clone())).await?)?;
        }
        if developer_facts.get(&STATE) != Some(&State::Owner.value()?) {
            let owner = Changing::new(developer).stating(State::Owner.stated()?);
            let _owner = Refusal::applied(&opened.writer.apply(platform.command("the developer owns their organization")?.changing(owner)).await?)?;
        }
        let node = if let Some(node) = held_node {
            node
        } else {
            let beginning = platform.command("begins the organization's membership")?;
            let node = Beginning::by(platform.wall(), beginning.transaction(), 0, &started, Under::of(kinds.membership.name(), kinds.membership.version())?)?
                .stating(Ask::Fact { attribute: STATE, value: State::Open.value()? });
            let _membership = Refusal::applied(&opened.writer.apply(beginning.beginning(node.clone())).await?)?;
            node.id()
        };
        if organization_held == Carrying::Free {
            let made = Starting::of_version_as(&kinds.organization, organization)?
                .stating(State::Active.stated()?)
                .stating(FactAsk::new(NAME, name, Stance::Assert))
                .stating(FactAsk::new(MEMBERS, state::id(node)?, Stance::Assert));
            let _organized = Refusal::applied(&opened.writer.apply(platform.command("starts an organization")?.starting(made)).await?)?;
        }
        Ok(Reply::ok(json!({"developer": developer.to_string(), "organization": organization.to_string(), "membership": node.to_string()})))
    }

    /// The membership node `developer` joined, when a start under these ids began one: found by its member, the developer, because a
    /// node's id is derived from its transaction and no fact of a stopped start names it. It is the node of this start only when no
    /// organization but `organization` names it, and an organization that is held names it.
    ///
    /// # Errors
    /// `CarriedIdsTaken` when another organization names the developer's node, or the organization is held and the developer joined no
    /// node; the refusals of reading the platform wall.
    async fn membership_of(&self, developer: Uuid, organization: Uuid, organization_held: &Carrying) -> Result<Option<Uuid>, Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let member = Read::<Change<Marked>>::of()?.equals(ChangeColumn::Reference(Atom::Record), Cell::Id(developer));
        let changes: Vec<Change<Marked>> = self.live.select(&opened.writer, &member).await?;
        match changes.first() {
            Some(change) => {
                let named = self.units_stating(MEMBERS, change.node()).await?;
                if named.iter().any(|unit| *unit != organization) {
                    return Err(Refusal::CarriedIdsTaken);
                }
                Ok(Some(change.node()))
            }
            None => match organization_held {
                Carrying::Held => Err(Refusal::CarriedIdsTaken),
                Carrying::Free => Ok(None),
            },
        }
    }

    /// Whether the unit whose current facts are `facts` is already the one a carried start names: it states `attribute` as `value`
    /// (held), or states nothing at all (not held yet). A unit that states something else, another account or name or another kind's
    /// facts, is `CarriedIdsTaken`.
    pub(super) fn held_as(facts: &BTreeMap<Uuid, FactValue>, attribute: Uuid, value: &FactValue) -> Result<Carrying, Refusal> {
        match Stated::of(facts, attribute) {
            Stated::Value(stated) if stated == value => Ok(Carrying::Held),
            Stated::Value(_other) => Err(Refusal::CarriedIdsTaken),
            Stated::Unstated if facts.is_empty() => Ok(Carrying::Free),
            Stated::Unstated => Err(Refusal::CarriedIdsTaken),
        }
    }
}

/// Whether a carried id names a unit the platform wall already holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carrying {
    /// The wall holds the unit the start names.
    Held,
    /// The wall holds nothing under the id.
    Free,
}
