//! The kinds the platform wall declares, each at the version the wall holds.

use super::attributes::{KEEPER_SECRET, KEYHOLDER, OPERATOR_SECRET, PRODUCTION_KEY, SANDBOX_KEY, TOKEN_AGENT, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL};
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
    /// The Product kind's version in force: active, then closing, then closed (ADR 0011), and stopped by its owner and restored (ADR
    /// 0017). Each platform wall takes it by its own move after the first (design.md 4.7: "A move may skip versions"), at its founding
    /// or, for a wall founded before it, when the front reopens the wall.
    pub(super) product: Version<Entity>,
    /// The Sandbox kind's version in force: active, then removed, when its developer is removed from the product. A platform wall takes
    /// it as it takes the Product kind's.
    pub(super) sandbox: Version<Entity>,
    pub(super) operator: Version<Entity>,
    pub(super) keeper: Version<Entity>,
    pub(super) key: Version<Entity>,
    /// The TokenKey kind (ADR 0005:71). A platform wall founded before it takes it when the front reopens the wall.
    pub(super) token_key: Version<Entity>,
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

    /// The Product kind of `wall`: its first version, and the one in force, the third. The second adds the steps active to closing and
    /// closing to closed (ADR 0011); the third adds active to stopped, stopped to active and stopped to closing (ADR 0017, point 1). Each
    /// changes nothing else, so every product an earlier version holds holds the next.
    fn product(wall: Uuid) -> Result<(Version<Entity>, Version<Entity>), Refusal> {
        let first = Self::entity_body(&[NAME, ORGANIZATION, PROJECT_WALL, LIVE_WALL])?;
        let (active, closing, closed, stopped) = (State::Active.text(), State::Closing.text(), State::Closed.text(), State::Stopped.text());
        let closes = first.clone().then(active, closing)?.then(closing, closed)?;
        let stops = closes.clone().then(active, stopped)?.then(stopped, active)?.then(stopped, closing)?;
        let (shelf, product_first) = Shelf::<Entity>::of(wall).declared("Product", first)?;
        let (shelf, _closes) = shelf.declared("Product", closes)?;
        Ok((product_first, shelf.declared("Product", stops)?.1))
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

    /// The TokenKey kind of `wall`: one unit for each token key of a wall, its settings, and the seed of the front's own key for it, a
    /// sensitive fact the engine seals.
    fn token_key(wall: Uuid) -> Result<Version<Entity>, Refusal> {
        let body = Self::entity_body(&[TOKEN_WALL, TOKEN_PUBLISHABLE, TOKEN_SETTINGS, TOKEN_AGENT, TOKEN_ORIGIN, TOKEN_KEY, TOKEN_MAKER])?.with(TOKEN_SECRET, Sensitivity::Sensitive)?;
        Ok(Shelf::<Entity>::of(wall).declared("TokenKey", body)?.1)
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
        })
    }
}
