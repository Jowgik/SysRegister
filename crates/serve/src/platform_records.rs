//! A probe, not a ruling (docs/defects.md rows 129 to 136; founder, 2026-12-17: "all of them. put agents"): two of the four admin
//! records the console's admin spec found in no source, declared as kinds a wall that is its own project holds, as the platform wall
//! holds Product and Organization (platform.rs, ADR 0005 section 1). It answers one question only: whether a wall of the engine can
//! hold a support issue and an incident under the sixteen bars. Where each record lives is the founder's to rule; nothing here is
//! taken into force on the platform wall (`Platform::found` is unchanged), and nothing calls this module but its own test
//! (crates/serve/tests/platform_records).
//!
//! The two other records are not here: a failed console sign-in is the console's (founder, 2026-11-26, "ok." to "Better Auth holding
//! sign-in only"), and what a configuration change is waits on his answer.

use base::fact::FactValue;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::{self, STATE};
use contract::attributes::{DEVELOPER, ORGANIZATION, PRODUCT};
use engine::command::{Changing, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::refusal::Refusal as EngineRefusal;
use record::fact::Stance;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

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

/// The two kinds, each the version a wall that is its own project declares.
#[derive(Debug)]
pub struct RecordKinds {
    issue: Version<Entity>,
    incident: Version<Entity>,
}

/// A text fact asked of a unit.
fn asked(attribute: Uuid, words: &str) -> Result<FactAsk, Refusal> {
    Ok(FactAsk::new(attribute, FactValue::text(words)?, Stance::Assert))
}

impl RecordKinds {
    /// The kinds of `wall`: SupportIssue (open, answered, closed; its organization, product and raiser as ids, its severity plain,
    /// its subject and body sensitive) and Incident (open, resolved; its severity and resolution plain, its summary sensitive).
    ///
    /// # Errors
    /// The kind unit's refusal of a body or a step.
    pub fn of(wall: Uuid) -> Result<Self, Refusal> {
        let (open, answered, closed) = (IssueState::Open.text(), IssueState::Answered.text(), IssueState::Closed.text());
        let issue = Entity::new(STATE, open, Sensitivity::NotSensitive, Access::Open)?
            .with(ORGANIZATION, Sensitivity::NotSensitive)?
            .with(PRODUCT, Sensitivity::NotSensitive)?
            .with(DEVELOPER, Sensitivity::NotSensitive)?
            .with(SEVERITY, Sensitivity::NotSensitive)?
            .with(SUBJECT, Sensitivity::Sensitive)?
            .with(BODY, Sensitivity::Sensitive)?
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
            issue: Shelf::<Entity>::of(wall).declared("SupportIssue", issue)?.1,
            incident: Shelf::<Entity>::of(wall).declared("Incident", incident)?.1,
        })
    }

    /// Every attribute the two kinds state, declared as the platform declares its own (`state::declared`, `state::declared_id`): what
    /// a founding of a wall that holds them declares.
    ///
    /// # Errors
    /// The engine's refusal of a declaration.
    pub fn declarations() -> Result<Vec<FactDeclaration>, Refusal> {
        let texts = [STATE, SUBJECT, BODY, SEVERITY, RESOLUTION].iter().map(|attribute| state::declared(*attribute));
        let ids = [ORGANIZATION, PRODUCT, DEVELOPER].iter().map(|attribute| state::declared_id(*attribute));
        texts.chain(ids).collect()
    }

    /// The two moves of `wall`, its own project, that take the kinds into force (design.md 4.7), each with its reason.
    ///
    /// # Errors
    /// The engine's refusal of a carried version.
    pub fn moves(&self, wall: Uuid) -> Result<Vec<(&'static str, Carried)>, Refusal> {
        let every = Self::declarations()?;
        Ok(vec![
            ("moves to the SupportIssue kind", Carried::moved_own(wall, &self.issue, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Incident kind", Carried::moved_own(wall, &self.incident, &every).map_err(EngineRefusal::Carry)?),
        ])
    }

    /// A support issue raised by `raiser` of `organization` about `product`.
    ///
    /// # Errors
    /// The abstract unit's refusal of a text or an id.
    pub fn issue(&self, organization: Uuid, product: Uuid, raiser: Uuid, severity: &Severity, subject: &str, body: &str) -> Result<Starting, Refusal> {
        Ok(Starting::of_version(&self.issue)?
            .stating(asked(STATE, IssueState::Open.text())?)
            .stating(FactAsk::new(ORGANIZATION, state::id(organization)?, Stance::Assert))
            .stating(FactAsk::new(PRODUCT, state::id(product)?, Stance::Assert))
            .stating(FactAsk::new(DEVELOPER, state::id(raiser)?, Stance::Assert))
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
