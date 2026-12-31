//! The kinds the platform wall declares, each at the version the wall holds.

use super::attributes::{ADMINISTERED_WALL, ADMINISTRATION_AGENT, ADMINISTRATION_SECRET, ISSUED_ENVIRONMENT, ISSUED_WALL, KEEPER_SECRET, KEYHOLDER, OPERATOR_SECRET, PRODUCTION_KEY, PRODUCT_PLAN, READINESS_CHECKS, READINESS_CLOSED, READINESS_MAKER, READINESS_OPENED, READINESS_VERSION, READINESS_WALL, SANDBOX_KEY, TOKEN_AGENT, TOKEN_ISSUER_KEY, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL, WEBHOOK_ENABLED_AFTER, WEBHOOK_MAKER, WEBHOOK_SIGNING_KEY, WEBHOOK_URL, WEBHOOK_WALL};
use base::id::Uuid;
use contract::attributes::{ACCOUNT, DEVELOPER, LIVE_WALL, MEMBERS, NAME, ORGANIZATION, PRODUCT, PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use contract::state::{STATE, State};
use unit::access::Access;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The platform's kinds, each the version the platform wall holds by its own move.
#[derive(Debug)]
pub struct Kinds {
    pub(super) developer: Version<Agent>,
    pub(super) organization: Version<Entity>,
    pub(super) membership: Version<Membership>,
    /// The Product kind's first version, which states no step: every platform wall takes it first, at its founding.
    pub(super) product_first: Version<Entity>,
    /// The Product kind's version in force: active, then closing, then closed (ADR 0011), stopped and restored (ADR 0017), and restored
    /// after its delete (ADR 0017:31), with the plan it was ordered on (ADR 0023, Shape C). Each platform wall takes it by its own move after the first (design.md 4.7: "A move may skip
    /// versions"), at its founding or, for a wall founded before it, when the front reopens the wall.
    pub(super) product: Version<Entity>,
    /// The Administration kind: one unit for each product wall, its platform administration agent and that agent's seed, a sensitive
    /// fact the engine seals (ADR 0017; founder, 2026-12-21: "then C"). A platform wall founded before it takes it when the front
    /// reopens the wall.
    pub(super) administration: Version<Entity>,
    /// The Sandbox kind's version in force: active, then removed, when its developer is removed from the product. A platform wall takes
    /// it as it takes the Product kind's.
    pub(super) sandbox: Version<Entity>,
    pub(super) operator: Version<Entity>,
    pub(super) keeper: Version<Entity>,
    pub(super) key: Version<Entity>,
    /// The `TokenKey` kind's version in force (ADR 0005:71). A platform wall founded before it takes it when the front reopens the wall.
    pub(super) token_key: Version<Entity>,
    /// The `WebhookEndpoint` kind (ADR 0023, Shape C): one unit for each endpoint, under the endpoint's id, active. It states no disabled
    /// state: whether an endpoint stands disabled is folded from its deliveries and its enables (`control::delivery::endpoints`), their one
    /// home. A platform wall founded before it takes it when the front reopens the wall.
    pub(super) webhook_endpoint: Version<Entity>,
    /// The `ReadinessRun` kind (ADR 0023, Shape C): one unit for each run, under the run's id, started once its checks are measured. A
    /// platform wall founded before it takes it when the front reopens the wall.
    pub(super) readiness_run: Version<Entity>,
    /// The `WallIssue` kind (ADR 0023, Shape C): one unit for each wall issued, started before the wall's founding act. A platform wall
    /// founded before it takes it when the front reopens the wall.
    pub(super) wall_issue: Version<Entity>,
}

impl Kinds {
    /// The entity kind `name` of `wall`, stating `attributes`.
    fn entity(wall: Uuid, name: &str, attributes: &[Uuid]) -> Result<Version<Entity>, Refusal> {
        Ok(Shelf::<Entity>::of(wall).declared(name, Self::entity_body(attributes)?)?.1)
    }

    /// The body of an entity kind that starts active and states `attributes`.
    fn entity_body(attributes: &[Uuid]) -> Result<Entity, Refusal> {
        let mut body = Entity::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open)?;
        for attribute in attributes {
            body = body.with(*attribute, Sensitivity::NotSensitive)?;
        }
        Ok(body)
    }

    /// The Product kind of `wall`: its first version, and the one in force, the fifth. The second adds the steps active to closing and
    /// closing to closed (ADR 0011); the third adds active to stopped, stopped to active and stopped to closing (ADR 0017, point 1); the
    /// fourth adds closing to active and closed to active, a restore after a delete (ADR 0017, point 1: "left by a restore"); the fifth
    /// adds the plan, a fact a product may state (ADR 0023, Shape C). Each changes nothing else, so every product an earlier version holds
    /// holds the next.
    fn product(wall: Uuid) -> Result<(Version<Entity>, Version<Entity>), Refusal> {
        let first = Self::entity_body(&[NAME, ORGANIZATION, PROJECT_WALL, LIVE_WALL])?;
        let (active, closing, closed, stopped) = (State::Active.text(), State::Closing.text(), State::Closed.text(), State::Stopped.text());
        let ending = first.clone().then(active, closing)?.then(closing, closed)?;
        let stops = ending.clone().then(active, stopped)?.then(stopped, active)?.then(stopped, closing)?;
        let restores = stops.clone().then(closing, active)?.then(closed, active)?;
        let planned = restores.clone().with(PRODUCT_PLAN, Sensitivity::NotSensitive)?;
        let (shelf, product_first) = Shelf::<Entity>::of(wall).declared("Product", first)?;
        let (shelf, _ending) = shelf.declared("Product", ending)?;
        let (shelf, _stops) = shelf.declared("Product", stops)?;
        let (shelf, _restores) = shelf.declared("Product", restores)?;
        Ok((product_first, shelf.declared("Product", planned)?.1))
    }

    /// The Administration kind of `wall`: the product wall, its administration agent, and the seed of that agent's key, sealed.
    fn administration(wall: Uuid) -> Result<Version<Entity>, Refusal> {
        let body = Self::entity_body(&[PRODUCT, ADMINISTERED_WALL, ADMINISTRATION_AGENT])?.with(ADMINISTRATION_SECRET, Sensitivity::Sensitive)?;
        Ok(Shelf::<Entity>::of(wall).declared("Administration", body)?.1)
    }

    /// The Sandbox kind of `wall` in force, the second: the first states no step, and the second adds the step active to removed and
    /// changes nothing else, so every sandbox the first version holds holds it.
    fn sandbox(wall: Uuid) -> Result<Version<Entity>, Refusal> {
        let first = Self::entity_body(&[PRODUCT, DEVELOPER, SANDBOX_WALL])?;
        let removes = first.clone().then(State::Active.text(), State::Removed.text())?;
        let (shelf, _first) = Shelf::<Entity>::of(wall).declared("Sandbox", first)?;
        Ok(shelf.declared("Sandbox", removes)?.1)
    }

    /// The Operator kind of `wall`: its one unit states the operator's secret, a sensitive fact the engine seals.
    fn operator(wall: Uuid) -> Result<Version<Entity>, Refusal> {
        let body = Entity::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open)?.with(OPERATOR_SECRET, Sensitivity::Sensitive)?;
        Ok(Shelf::<Entity>::of(wall).declared("Operator", body)?.1)
    }

    /// The Keeper kind of `wall`: one unit for each product the front founds a project of, its seed a sensitive fact the engine seals.
    fn keeper(wall: Uuid) -> Result<Version<Entity>, Refusal> {
        let mut body = Entity::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open)?.with(KEEPER_SECRET, Sensitivity::Sensitive)?;
        for attribute in [PRODUCT, PROJECT_WALL, KEYHOLDER] {
            body = body.with(attribute, Sensitivity::NotSensitive)?;
        }
        Ok(Shelf::<Entity>::of(wall).declared("Keeper", body)?.1)
    }

    /// The `TokenKey` kind of `wall` in force, the second: one unit for each token key of a wall, its settings, and the seed of the front's
    /// own key for it, a sensitive fact the engine seals. The second version adds the issuer's public key and changes nothing else, so
    /// every token key the first version holds holds it.
    fn token_key(wall: Uuid) -> Result<Version<Entity>, Refusal> {
        let first = Self::entity_body(&[TOKEN_WALL, TOKEN_PUBLISHABLE, TOKEN_SETTINGS, TOKEN_AGENT, TOKEN_ORIGIN, TOKEN_KEY, TOKEN_MAKER])?.with(TOKEN_SECRET, Sensitivity::Sensitive)?;
        let keeps = first.clone().with(TOKEN_ISSUER_KEY, Sensitivity::NotSensitive)?;
        let (shelf, _first) = Shelf::<Entity>::of(wall).declared("TokenKey", first)?;
        Ok(shelf.declared("TokenKey", keeps)?.1)
    }

    /// The platform's kinds of `wall`, which is its own project.
    pub(super) fn of(wall: Uuid) -> Result<Self, Refusal> {
        let (developer, owner, open) = (State::Developer.text(), State::Owner.text(), State::Open.text());
        let developer_kind = Agent::new(STATE, developer, Sensitivity::NotSensitive, Access::Open)?
            .with(ACCOUNT, Sensitivity::NotSensitive)?
            .then(developer, owner)?
            .then(owner, developer)?;
        let membership = Membership::stating(STATE, Sensitivity::NotSensitive, Access::Open, &[open], &[owner, developer], Direction::Flat)?
            .rule(open, owner, Count::at_least(1), Count::any())?
            .rule(open, developer, Count::any(), Count::any())?
            .declared()?;
        let (product_first, product) = Self::product(wall)?;
        Ok(Self {
            developer: Shelf::<Agent>::of(wall).declared("Developer", developer_kind)?.1,
            organization: Self::entity(wall, "Organization", &[NAME, MEMBERS])?,
            membership: Shelf::<Membership>::of(wall).declared("Membership", membership)?.1,
            product_first,
            product,
            sandbox: Self::sandbox(wall)?,
            operator: Self::operator(wall)?,
            keeper: Self::keeper(wall)?,
            key: Self::entity(wall, "Key", &[PRODUCT, SANDBOX_KEY, PRODUCTION_KEY])?,
            token_key: Self::token_key(wall)?,
            administration: Self::administration(wall)?,
            webhook_endpoint: Self::entity(wall, "WebhookEndpoint", &[WEBHOOK_WALL, WEBHOOK_URL, WEBHOOK_SIGNING_KEY, WEBHOOK_ENABLED_AFTER, WEBHOOK_MAKER])?,
            readiness_run: Self::entity(wall, "ReadinessRun", &[READINESS_WALL, READINESS_VERSION, READINESS_OPENED, READINESS_CLOSED, READINESS_CHECKS, READINESS_MAKER])?,
            wall_issue: Self::entity(wall, "WallIssue", &[ISSUED_WALL, ISSUED_ENVIRONMENT])?,
        })
    }
}
