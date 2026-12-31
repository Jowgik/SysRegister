//! A probe, not a ruling (docs/defects.md rows 129 to 136; founder, 2026-12-17: "all of them. put agents"): two of the four admin
//! records the console's admin spec found in no source, declared as kinds a wall that is its own project holds, as the platform wall
//! holds Product and Organization (platform.rs, ADR 0005 section 1). It answers one question only: whether a wall of the engine can
//! hold a support issue and an incident under the sixteen bars. Where each record lives is the founder's to rule; nothing here is
//! taken into force on the platform wall (`Platform::found` is unchanged), and nothing calls this module but its own test
//! (`crates/serve/tests/platform_records`).
//!
//! The two other records are not here: a failed console sign-in is the console's (founder, 2026-11-26, "ok." to "Better Auth holding
//! sign-in only"), and what a configuration change is waits on his answer.

use base::fact::{FactValue, Need};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::{self, STATE};
use engine::command::{Changing, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::refusal::Refusal as EngineRefusal;
use record::fact::Stance;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The kind name of a support issue.
pub const ISSUE_KIND: &str = "SupportIssue";
/// The link field naming the organization an issue is about.
pub const ORGANIZATION_LINK: &str = "organization";
/// The link field naming the product an issue is about.
pub const PRODUCT_LINK: &str = "product";
/// The link field naming the developer who raised an issue.
pub const DEVELOPER_LINK: &str = "developer";
/// The one state of a linked organization, product or developer.
const TARGET_STATE: &str = "active";

/// A support issue's subject, as its raiser wrote it: a sensitive fact, since a person may write personal data in it (design.md:153).
pub const SUBJECT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c10);
/// A support issue's body, or an incident's summary: sensitive for the same reason.
pub const BODY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c11);
/// A record's severity, one word of `Severity`.
pub const SEVERITY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c12);
/// An incident's resolution, stated by the act that resolves it.
pub const RESOLUTION: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c13);

/// The states of a support issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueState {
    /// Raised, waiting on the admin.
    Open,
    /// The admin answered; waiting on the raiser.
    Answered,
    /// Closed by the raiser or the admin; no step leaves it.
    Closed,
}

impl IssueState {
    /// The state's name as the kind states it.
    #[must_use]
    pub const fn text(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Answered => "answered",
            Self::Closed => "closed",
        }
    }
}

/// The states of an incident.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncidentState {
    /// Opened by the admin or an alert.
    Open,
    /// Resolved, with its resolution stated; no step leaves it.
    Resolved,
}

impl IncidentState {
    /// The state's name as the kind states it.
    #[must_use]
    pub const fn text(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Resolved => "resolved",
        }
    }
}

/// A severity. The probe's four words are Supabase's four support severities (docs/guides/platform/sla: Urgent, High, Normal, Low);
/// the console spec's alert priorities are Critical, High and Medium. Which set holds is a question to the founder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Severity {
    /// Full or partial outage.
    Urgent,
    /// Major function impaired.
    High,
    /// A part not working as documented, or a question.
    Normal,
    /// A request for information or a feature.
    Low,
}

impl Severity {
    /// The severity's word as a fact states it.
    #[must_use]
    pub const fn text(&self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::High => "high",
            Self::Normal => "normal",
            Self::Low => "low",
        }
    }
}

/// The kinds of `wall`: the three units a support issue links to, the link node kind, and `SupportIssue` and Incident.
#[derive(Debug)]
pub struct RecordKinds {
    issue: Version<Entity>,
    incident: Version<Entity>,
    organization: Version<Entity>,
    product: Version<Entity>,
    developer: Version<Entity>,
    link: Version<Membership>,
}

/// A text fact asked of a unit.
fn asked(attribute: Uuid, words: &str) -> Result<FactAsk, Refusal> {
    Ok(FactAsk::new(attribute, FactValue::text(words)?, Stance::Assert))
}

impl RecordKinds {
    /// The kinds of `wall`: Organization, Product and Developer (each one active state), the `IssueLink` membership kind joining
    /// a support issue to one of them, `SupportIssue` (open, answered, closed; its organization, product and developer as links, its
    /// severity plain, its subject and body sensitive) and Incident (open, resolved; its severity and resolution plain, its summary
    /// sensitive).
    ///
    /// # Errors
    /// The kind unit's refusal of a body, a link or a step.
    pub fn of(wall: Uuid) -> Result<Self, Refusal> {
        let target = || Entity::new(STATE, TARGET_STATE, Sensitivity::NotSensitive, Access::Open);
        let organization = Shelf::<Entity>::of(wall).declared("Organization", target()?)?.1;
        let product = Shelf::<Entity>::of(wall).declared("Product", target()?)?.1;
        let developer = Shelf::<Entity>::of(wall).declared("Developer", target()?)?.1;
        let (open, answered, closed) = (IssueState::Open.text(), IssueState::Answered.text(), IssueState::Closed.text());
        let link = Membership::stating(STATE, Sensitivity::NotSensitive, Access::Open, &[open], &[TARGET_STATE, open, answered, closed], Direction::Flat)?
            .rule(open, TARGET_STATE, Count::any(), Count::any())?
            .rule(open, open, Count::any(), Count::any())?
            .rule(open, answered, Count::any(), Count::any())?
            .rule(open, closed, Count::any(), Count::any())?
            .declared()?
            .of_member_kinds(&[ISSUE_KIND, "Organization", "Product", "Developer"])?;
        let link = Shelf::<Membership>::of(wall).declared("IssueLink", link)?.1;
        let issue = Entity::new(STATE, open, Sensitivity::NotSensitive, Access::Open)?
            .with(SEVERITY, Sensitivity::NotSensitive)?
            .with(SUBJECT, Sensitivity::Sensitive)?
            .with(BODY, Sensitivity::Sensitive)?
            .linked_in(ORGANIZATION_LINK, "Organization", "IssueLink", open, Need::Required)?
            .linked_in(PRODUCT_LINK, "Product", "IssueLink", open, Need::Required)?
            .linked_in(DEVELOPER_LINK, "Developer", "IssueLink", open, Need::Required)?
            .then(open, answered)?
            .then(answered, open)?
            .then(answered, closed)?
            .then(open, closed)?;
        let (begun, resolved) = (IncidentState::Open.text(), IncidentState::Resolved.text());
        let incident = Entity::new(STATE, begun, Sensitivity::NotSensitive, Access::Open)?
            .with(SEVERITY, Sensitivity::NotSensitive)?
            .with(BODY, Sensitivity::Sensitive)?
            .with(RESOLUTION, Sensitivity::NotSensitive)?
            .then(begun, resolved)?;
        Ok(Self {
            issue: Shelf::<Entity>::of(wall).declared(ISSUE_KIND, issue)?.1,
            incident: Shelf::<Entity>::of(wall).declared("Incident", incident)?.1,
            organization,
            product,
            developer,
            link,
        })
    }

    /// Every attribute the kinds state, declared as the platform declares its own (`state::declared`): what a founding of a wall
    /// that holds them declares.
    ///
    /// # Errors
    /// The engine's refusal of a declaration.
    pub fn declarations() -> Result<Vec<FactDeclaration>, Refusal> {
        [STATE, SUBJECT, BODY, SEVERITY, RESOLUTION].iter().map(|attribute| state::declared(*attribute)).collect()
    }

    /// The moves of `wall`, its own project, that take the kinds into force (design.md 4.7), each with its reason.
    ///
    /// # Errors
    /// The engine's refusal of a carried version.
    pub fn moves(&self, wall: Uuid) -> Result<Vec<(&'static str, Carried)>, Refusal> {
        let every = Self::declarations()?;
        Ok(vec![
            ("moves to the Organization kind", Carried::moved_own(wall, &self.organization, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Product kind", Carried::moved_own(wall, &self.product, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Developer kind", Carried::moved_own(wall, &self.developer, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the IssueLink kind", Carried::moved_own(wall, &self.link, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the SupportIssue kind", Carried::moved_own(wall, &self.issue, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Incident kind", Carried::moved_own(wall, &self.incident, &every).map_err(EngineRefusal::Carry)?),
        ])
    }

    /// A start of the organization unit.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    pub fn organization_start(&self) -> Result<Starting, Refusal> {
        Self::target_start(&self.organization)
    }

    /// A start of the product unit.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    pub fn product_start(&self) -> Result<Starting, Refusal> {
        Self::target_start(&self.product)
    }

    /// A start of the developer unit.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    pub fn developer_start(&self) -> Result<Starting, Refusal> {
        Self::target_start(&self.developer)
    }

    /// A start of one of the three linked target kinds, in its one state.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    fn target_start(version: &Version<Entity>) -> Result<Starting, Refusal> {
        Ok(Starting::of_version(version)?.stating(asked(STATE, TARGET_STATE)?))
    }

    /// A support issue start stating `state` as its first state; any state but `open` is refused at start.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    pub fn issue_in_state(&self, state: &str, severity: &Severity, subject: &str, body: &str) -> Result<Starting, Refusal> {
        Ok(Starting::of_version(&self.issue)?
            .stating(asked(STATE, state)?)
            .stating(asked(SEVERITY, severity.text())?)
            .stating(asked(SUBJECT, subject)?)
            .stating(asked(BODY, body)?))
    }

    /// The issue `issue` moved to `to`.
    ///
    /// # Errors
    /// The abstract unit's refusal of the state's text.
    pub fn issue_moved(issue: Uuid, to: &IssueState) -> Result<Changing, Refusal> {
        Ok(Changing::new(issue).stating(asked(STATE, to.text())?))
    }

    /// An incident of `severity`, summed up by `summary`.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    pub fn incident(&self, severity: &Severity, summary: &str) -> Result<Starting, Refusal> {
        Ok(Starting::of_version(&self.incident)?
            .stating(asked(STATE, IncidentState::Open.text())?)
            .stating(asked(SEVERITY, severity.text())?)
            .stating(asked(BODY, summary)?))
    }

    /// The incident `incident` resolved, its resolution stated by the same act.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text.
    pub fn resolved(incident: Uuid, resolution: &str) -> Result<Changing, Refusal> {
        Ok(Changing::new(incident).stating(asked(STATE, IncidentState::Resolved.text())?).stating(asked(RESOLUTION, resolution)?))
    }
}
