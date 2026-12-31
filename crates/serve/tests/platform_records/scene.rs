//! The scene each check stands on: an engine on a database of its own (`support::project::engine_on`), and a wall that is its own
//! project, founded as the platform wall is founded (`Platform::found`: a fresh operator, its kinds taken into force by its own moves),
//! holding the probe's two kinds (`serve::platform_records`).

use action::operation::Operation;
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::STATE;
use engine::command::{Command, Starting, Unparsed, Written};
use engine::outcome::{Applied, Outcome};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use serde_json::{json, Value};
use serve::platform_records::{BODY, DEVELOPER_LINK, ISSUE_KIND, IssueState, ORGANIZATION_LINK, PRODUCT_LINK, RecordKinds, SEVERITY, SUBJECT, Severity};
use std::sync::Arc;
use support::failure::Failure;
use trigger::key::OriginKey;

/// A secret of 32 bytes from two issued ids.
pub(crate) fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// An engine on a database of its own, under the tests' key service.
///
/// # Errors
/// As `support::project::engine_on`.
pub(crate) async fn engine() -> Result<Walls, Failure> {
    let keys: Arc<dyn engine::keys::KeyService> = engine::keys::empty();
    support::project::engine_on(&keys).await
}

/// One wall of the probe: its writer, the ids its acts are signed under, its operator's seed, its kinds and the three linked units.
pub(crate) struct Wall {
    pub(crate) writer: Writer,
    pub(crate) place: Place,
    pub(crate) seed: Vec<u8>,
    pub(crate) kinds: RecordKinds,
    pub(crate) organization: Uuid,
    pub(crate) product: Uuid,
    pub(crate) developer: Uuid,
}

impl Wall {
    /// A wall founded on `walls` by a fresh operator on the system clock.
    ///
    /// # Errors
    /// As `founded_on`.
    pub(crate) async fn founded(walls: &Walls) -> Result<Self, Failure> {
        Box::pin(Self::founded_on(walls, Clock::System)).await
    }

    /// A wall founded on `walls` by a fresh operator on `clock`, its kinds taken into force by its own moves, and its
    /// organization, product and developer started for the issue links.
    ///
    /// # Errors
    /// Any refusal of the founding, of a move or of a start, shown.
    pub(crate) async fn founded_on(walls: &Walls, clock: Clock) -> Result<Self, Failure> {
        let foundation = walls.foundation(clock).await?;
        let wall = foundation.wall();
        let operator = Founder::of(wall)?;
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), operator.agent()), id::issue());
        let seed = secret();
        let key = OriginKey::new(|named| place.key().named(named), &seed)?;
        let public = key.public();
        let declarations = RecordKinds::declarations()?;
        let founding = operator.command(place.signer(key, id::issue())?, "founds the probe's wall", &declarations)?;
        let (writer, outcome) = walls.found(foundation, public, founding).await?;
        let _founded = applied(outcome, "the founding")?;
        let kinds = RecordKinds::of(wall)?;
        let mut founded = Self { writer, place, seed, kinds, organization: id::issue(), product: id::issue(), developer: id::issue() };
        for (reason, carried) in founded.kinds.moves(wall)? {
            let mut command = founded.command(reason)?;
            for fact in carried.facts()? {
                command = command.action_stating(fact);
            }
            let _moved = applied(founded.writer.apply(command).await?, reason)?;
        }
        let organization = founded.kinds.organization_start()?;
        let organization = founded.start_unit("starts an organization", organization).await?;
        let product = founded.kinds.product_start()?;
        let product = founded.start_unit("starts a product", product).await?;
        let developer = founded.kinds.developer_start()?;
        let developer = founded.start_unit("starts a developer", developer).await?;
        founded.organization = organization;
        founded.product = product;
        founded.developer = developer;
        Ok(founded)
    }

    /// Starts one unit and returns its id.
    ///
    /// # Errors
    /// Any refusal of the start, shown.
    async fn start_unit(&self, reason: &str, start: Starting) -> Result<Uuid, Failure> {
        let done = applied(self.writer.apply(self.command(reason)?.starting(start)).await?, reason)?;
        done.versions().first().map(record::state::VersionRow::unit).ok_or_else(|| Failure::missing("unit started", &done).within(reason))
    }

    /// The wall's id.
    pub(crate) fn id(&self) -> Uuid {
        self.place.wall()
    }

    /// A signed body applied to the wall, as the written-command path reads it and expands its links.
    ///
    /// # Errors
    /// The refusal of the key, the body hash, the operation action or the writer, shown.
    pub(crate) async fn written(&self, body: String, operation: Operation) -> Result<Outcome, Failure> {
        let key = OriginKey::new(|named| self.place.key().named(named), &self.seed)?;
        let signer = self.place.signer(key, id::issue())?;
        let bytes = body.into_bytes();
        let hash = Written::hash_of(&bytes)?;
        let action = operation.action()?;
        let received = signer.sign(hash, action)?;
        Ok(self.writer.apply(Unparsed::new(received, bytes)).await?)
    }

    /// The written body starting a support issue about `product`, linked to the wall's organization and developer.
    ///
    /// # Errors
    /// The refusal of the JSON body, shown.
    pub(crate) fn issue_body(&self, product: Uuid, severity: &Severity, subject: &str, body: &str) -> Result<String, Failure> {
        let field = |attribute: Uuid, value: &str| json!({"attribute": attribute.to_string(), "value": {"type": "text", "value": value}, "stance": "assert"});
        let value: Value = json!({
            "reason": "raises a support issue",
            "declarations": [],
            "kinds_declared": [],
            "nodes_begun": [],
            "transfers": [],
            "starts": [{
                "kind": ISSUE_KIND,
                "version": 1_i64,
                "facts": [
                    field(STATE, IssueState::Open.text()),
                    field(SEVERITY, severity.text()),
                    field(SUBJECT, subject),
                    field(BODY, body),
                ],
                "links": [
                    {"field": ORGANIZATION_LINK, "unit": self.organization.to_string()},
                    {"field": PRODUCT_LINK, "unit": product.to_string()},
                    {"field": DEVELOPER_LINK, "unit": self.developer.to_string()},
                ],
            }],
            "changes": [],
            "reads": [],
            "joins": [],
            "leaves": [],
            "keys_begun": [],
            "keys_ended": [],
            "trigger_facts": [],
            "trigger_under": "generic",
            "action_facts": [],
            "transaction_facts": [],
            "transaction_under": "generic",
            "call": "nothing",
        });
        Ok(serde_json::to_string(&value)?)
    }

    /// Raises a support issue about `product` through the written body and returns the issue unit.
    ///
    /// # Errors
    /// Any refusal of the body, the writer or the applied outcome, shown.
    pub(crate) async fn raise(&self, product: Uuid, severity: &Severity, subject: &str, body: &str) -> Result<Uuid, Failure> {
        let text = self.issue_body(product, severity, subject, body)?;
        let done = applied(self.written(text, Operation::Start).await?, "the issue's raising")?;
        done.versions().first().map(record::state::VersionRow::unit).ok_or_else(|| Failure::missing("unit started by the issue's raising", &done))
    }

    /// A command of the operator, for `reason`.
    ///
    /// # Errors
    /// The refusal of the key or the reason, shown.
    pub(crate) fn command(&self, reason: &str) -> Result<Command, Failure> {
        self.signed_with(&self.seed, reason)
    }

    /// A command under the operator's ids signed with `seed`, which may not be the operator's.
    ///
    /// # Errors
    /// As `command`.
    pub(crate) fn signed_with(&self, seed: &[u8], reason: &str) -> Result<Command, Failure> {
        let key = OriginKey::new(|named| self.place.key().named(named), seed)?;
        Ok(Command::new(self.place.signer(key, id::issue())?, String::from(reason), Vec::new())?)
    }
}

/// The outcome must be applied: what it applied.
///
/// # Errors
/// Any other outcome, named with `what`.
pub(crate) fn applied(outcome: Outcome, what: &str) -> Result<Applied, Failure> {
    match outcome {
        Outcome::Applied(done) => Ok(done),
        Outcome::Refused(done) => Err(Failure::unequal("the outcome", "applied", &("refused", done.cause().code(), done.cause())).within(what)),
        Outcome::Repeated(done) => Err(Failure::unequal("the outcome", "applied", &("a repeat of", done.cause())).within(what)),
        Outcome::Unproven(refusal) => Err(Failure::unequal("the outcome", "applied", &("unproven", refusal)).within(what)),
    }
}

/// The outcome must be a refusal recorded with the code `code`, first or as a repeat: the transaction that records it, or the first
/// refusal's for a repeat.
///
/// # Errors
/// Any other outcome or code, named with `what`.
pub(crate) fn refused(outcome: Outcome, code: &str, what: &str) -> Result<Uuid, Failure> {
    match outcome {
        Outcome::Refused(done) if done.cause().code() == code => Ok(done.transaction()),
        Outcome::Repeated(done) if done.cause().code() == code => Ok(done.first()),
        Outcome::Refused(done) => Err(Failure::unequal("the refusal's code", code, &("refused", done.cause().code(), done.cause())).within(what)),
        Outcome::Repeated(done) => Err(Failure::unequal("the refusal's code", code, &("a repeat of", done.cause())).within(what)),
        Outcome::Applied(done) => Err(Failure::unequal("the refusal's code", code, &("applied", done.transaction())).within(what)),
        Outcome::Unproven(refusal) => Err(Failure::unequal("the refusal's code", code, &("unproven", refusal)).within(what)),
    }
}
