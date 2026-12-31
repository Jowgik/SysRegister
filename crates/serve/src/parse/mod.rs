//! A request read, by its route's one parser, into what it carries.

pub mod asking;

use crate::listing::Listing;
use crate::request::Parsed;
use crate::route::{self, Route};
use crate::{app_users, byname, deploy, effects, keys, query, units_page};
use asking::Asking;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Asked, Environment, Read as SignedRead};

/// What `read` makes of the id the path names as `text`.
///
/// # Errors
/// The refusal of a text that is no id; those of `read`.
fn on(text: &str, read: impl FnOnce(Uuid) -> Result<Parsed, Refusal>) -> Result<Parsed, Refusal> {
    read(wire::path_id(text)?)
}

impl Parsed {
    /// The request read into what it carries, per route, from its method, path, query, proof header and body: the one reading the
    /// front's server and its proof predicate both take. Each route's ids are read first, then its proof, then its body.
    ///
    /// # Errors
    /// The route's own refusals; `ProofMissing` for a signed route that carries no proof.
    pub fn read(method: &str, path: &str, target: &str, query: Option<&str>, proof: Option<&[u8]>, body: &[u8], platform: Uuid) -> Result<Self, Refusal> {
        let asking = Asking { method, path, target, query, proof, body, platform };
        match Route::of(method, path)? {
            Route::Contract => Ok(Self::Contract),
            Route::Walls => Ok(Self::Walls { received: asking.ordered()?, environment: Environment::requested(&wire::json::<route::body::Walls>(body)?)? }),
            Route::Founding { wall } => {
                on(wall, |wall| Ok(Self::Founding { wall, received: asking.ordered()?, founding: Box::new(wire::FoundingAsked::of(&wire::json::<route::body::Founding>(body)?)?) }))
            }
            Route::Acts { wall } => on(wall, |wall| Ok(Self::Acts { wall, act: wire::Act::of(wire::json::<route::body::Acts>(body)?, wall, platform)? })),
            Route::Deploy { wall } => on(wall, |project| Ok(Self::Deploy { project, deploy: deploy::Deploy::of(wire::json::<route::body::Deploy>(body)?, project)? })),
            Route::Platform => Ok(Self::Platform),
            Route::Developer => Ok(Self::Developer { received: asking.ordered()?, body: asking.body() }),
            Route::Products => Ok(Self::Products { received: asking.ordered()?, body: asking.body() }),
            Route::ProductsOf => Ok(Self::ProductsOf { received: asking.ordered_read()?, query: asking.query() }),
            Route::Members { product } => on(product, |product| Ok(Self::Members { product, received: asking.ordered()?, body: asking.body() })),
            Route::NamedAct { wall } => on(wall, |wall| Ok(Self::NamedAct { wall, asked: byname::NamedAct::of(wire::json::<route::body::NamedAct>(body)?, wall)? })),
            Route::NamedUnit { wall, unit } => on(wall, |wall| Ok(Self::NamedUnit { wall, read: byname::NamedRead::of(wire::json::<route::body::NamedUnit>(body)?, wall, unit)? })),
            Route::Live { product } => on(product, |product| Ok(Self::Live { product, received: asking.ordered()?, body: asking.body() })),
            Route::NewKey { product } => on(product, |product| Ok(Self::NewKey { product, received: asking.ordered()?, body: asking.body() })),
            Route::KeysOf { product } => on(product, |product| Ok(Self::KeysOf { product, received: asking.ordered_read()? })),
            Route::EndKey { product, key } => on(product, |product| Ok(Self::EndKey { product, key: wire::path_id(key)?, received: asking.ordered()?, body: asking.body() })),
            Route::Delete { product } => on(product, |product| Ok(Self::Delete { product, received: asking.ordered()?, body: asking.body() })),
            Route::Reads { wall } => on(wall, |wall| Ok(Self::Facts { wall, read: SignedRead::facts(&wire::json::<route::body::Reads>(body)?, wall)? })),
            Route::Replay { wall } => on(wall, |wall| Ok(Self::Replay { wall, read: SignedRead::replay(asking.needed()?, wall)? })),
            Route::Outcome { wall, transaction } => on(wall, |wall| Ok(Self::Outcome { wall, read: SignedRead::outcome(asking.needed()?, wall, transaction)? })),
            Route::Kinds { wall } => on(wall, |wall| Ok(Self::Kinds { wall, read: SignedRead::kinds(asking.needed()?, wall)? })),
            Route::Usage { wall } => on(wall, |wall| Ok(Self::Usage { wall, read: SignedRead::usage(asking.needed()?, wall)? })),
            Route::Heads { wall, number } => on(wall, |wall| Ok(Self::Heads { wall, read: wire::NumberRead::heads(asking.needed()?, wall, number)? })),
            Route::KindDeclaring { wall, kind } => on(wall, |wall| Ok(Self::KindDeclaring { wall, read: wire::KindRead::declaring(asking.needed()?, wall, kind)? })),
            Route::UnitVersions { wall, unit } => on(wall, |wall| Ok(Self::UnitVersions { wall, read: SignedRead::versions(asking.needed()?, wall, unit)? })),
            Route::UnitsOf { wall } => on(wall, |wall| Self::units_of(&asking, wall)),
            Route::UnitsCount { wall } => on(wall, |wall| Ok(Self::UnitsCount { wall, received: asking.signed(wall, Asked::UnitCounts)?, query: asking.query() })),
            Route::Place { key } => Ok(Self::Place { ask: keys::PlaceAsk::parse(asking.needed()?, key)? }),
            Route::NodeMembers { wall, node } => on(wall, |wall| Ok(Self::NodeMembers { wall, read: SignedRead::members(asking.needed()?, wall, node)? })),
            Route::ActsList { wall } => on(wall, |wall| Ok(Self::ActsList { wall, received: asking.signed(wall, Asked::Acts)?, listing: Listing::Filtered(asking.query()) })),
            Route::Deploys { wall } => on(wall, |wall| Ok(Self::ActsList { wall, received: asking.signed(wall, Asked::Acts)?, listing: Listing::Deploys })),
            Route::ActsCount { wall } => on(wall, |wall| Ok(Self::ActsCount { wall, received: asking.signed(wall, Asked::Acts)?, query: asking.query() })),
            Route::WebhooksList { wall } => on(wall, |wall| Ok(Self::WebhooksList { wall, received: asking.signed(wall, Asked::Webhooks)? })),
            Route::WebhookAdd { wall } => on(wall, |wall| Ok(Self::WebhookAdd { wall, received: asking.signed_path(wall, Asked::Webhooks)?, body: asking.body() })),
            Route::WebhookEnable { wall, endpoint } => {
                on(wall, |wall| Ok(Self::WebhookEnable { wall, endpoint: wire::path_id(endpoint)?, received: asking.signed_path(wall, Asked::Webhooks)?, body: asking.body() }))
            }
            Route::ReadinessList { wall } => on(wall, |wall| Ok(Self::ReadinessList { wall, received: asking.signed(wall, Asked::ReadinessRuns)? })),
            Route::ReadinessAdd { wall } => on(wall, |wall| Ok(Self::ReadinessAdd { wall, received: asking.signed_path(wall, Asked::ReadinessRuns)?, body: asking.body() })),
            Route::ExportAdd { wall } => on(wall, |wall| Ok(Self::ExportAdd { wall, received: asking.signed_path(wall, Asked::Exports)?, body: asking.body() })),
            Route::ExportDump { wall, through } => on(wall, |wall| Self::export_dump(&asking, wall, through)),
            Route::VerifyAdd { wall } => on(wall, |wall| Ok(Self::VerifyAdd { wall, received: asking.signed_path(wall, Asked::Verify)?, body: asking.body() })),
            Route::Telemetry { wall } => on(wall, |wall| Ok(Self::Telemetry { wall, received: asking.signed(wall, Asked::Telemetry)? })),
            Route::FrontTelemetry => Ok(Self::FrontTelemetry { received: asking.ordered_read()? }),
            Route::Invited { organization } => on(organization, |organization| Ok(Self::Invited { organization, received: asking.ordered()?, body: asking.body() })),
            Route::Rename { product } => on(product, |product| Ok(Self::Rename { product, received: asking.ordered()?, body: asking.body() })),
            Route::Stop { product } => on(product, |product| Ok(Self::Stop { product, received: asking.ordered()?, body: asking.body() })),
            Route::Restore { product } => on(product, |product| Ok(Self::Restore { product, received: asking.ordered()?, body: asking.body() })),
            Route::AdminStop { product } => on(product, |product| Ok(Self::AdminStop { product, received: asking.ordered()?, body: asking.body() })),
            Route::AdminRestore { product } => on(product, |product| Ok(Self::AdminRestore { product, received: asking.ordered()?, body: asking.body() })),
            Route::AdminDelete { product } => on(product, |product| Ok(Self::AdminDelete { product, received: asking.ordered()?, body: asking.body() })),
            Route::AdminRollback { product } => on(product, |product| Ok(Self::AdminRollback { product, received: asking.ordered()?, body: asking.body() })),
            Route::RemoveMember { product, member } => {
                on(product, |product| Ok(Self::RemoveMember { product, member: wire::path_id(member)?, received: asking.ordered()?, body: asking.body() }))
            }
            Route::AgentKeys { wall, agent } => on(wall, |wall| Ok(Self::AgentKeys { wall, agent: wire::path_id(agent)?, received: asking.signed(wall, Asked::AgentKeys)? })),
            Route::UnitNodes { wall, unit } => on(wall, |wall| Ok(Self::UnitNodes { wall, unit: wire::path_id(unit)?, received: asking.signed(wall, Asked::UnitNodes)?, query: asking.query() })),
            Route::Grants { wall } => on(wall, |wall| Ok(Self::Grants { wall, received: asking.signed(wall, Asked::Grants)?, query: asking.query() })),
            Route::KindVersions { wall, kind } => {
                on(wall, |wall| Ok(Self::KindVersions { wall, kind: wire::unescaped(kind)?, received: asking.signed(wall, Asked::KindVersions)?, query: asking.query() }))
            }
            Route::Statement { wall, unit } => on(wall, |wall| Ok(Self::Statement { wall, unit: wire::path_id(unit)?, received: asking.signed(wall, Asked::Statement)?, query: asking.query() })),
            Route::AsOf { wall, unit } => on(wall, |wall| Ok(Self::AsOf { wall, unit: wire::path_id(unit)?, received: asking.signed(wall, Asked::AsOf)?, query: asking.query() })),
            Route::Dated { wall, unit } => on(wall, |wall| Ok(Self::Dated { wall, unit: wire::path_id(unit)?, received: asking.signed(wall, Asked::Dated)?, query: asking.query() })),
            Route::Graph { wall } => on(wall, |wall| Ok(Self::Graph { wall, received: asking.signed(wall, Asked::Graph)?, body: asking.body() })),
            Route::Operations => Ok(Self::Operations { received: asking.ordered_read()?, query: asking.query() }),
            Route::TokenKeyAdd { wall } => on(wall, |wall| Ok(Self::TokenKeyAdd { wall, received: asking.signed(wall, Asked::TokenKeys)?, body: asking.body() })),
            Route::TokenKeys { wall } => on(wall, |wall| Ok(Self::TokenKeys { wall, received: asking.signed(wall, Asked::TokenKeys)? })),
            Route::TokenKeySettings { wall, publishable } => {
                on(wall, |wall| Ok(Self::TokenKeySettings { wall, publishable: wire::path_id(publishable)?, received: asking.signed(wall, Asked::TokenKeys)?, body: asking.body() }))
            }
            Route::SignIn { wall } => on(wall, |wall| Ok(Self::SignIn { wall, ask: app_users::SignInAsk::of(wire::json::<route::body::SignIn>(body)?)? })),
            Route::EffectReserve { wall } => on(wall, |wall| Ok(Self::Effect { wall, action: effects::EffectRoute::Reserve, received: asking.signed(wall, Asked::EffectReserve)?, body: asking.body() })),
            Route::EffectConfirm { wall } => on(wall, |wall| Ok(Self::Effect { wall, action: effects::EffectRoute::Confirm, received: asking.signed(wall, Asked::EffectConfirm)?, body: asking.body() })),
            Route::EffectRelease { wall } => on(wall, |wall| Ok(Self::Effect { wall, action: effects::EffectRoute::Release, received: asking.signed(wall, Asked::EffectRelease)?, body: asking.body() })),
            Route::EffectReconcile { wall } => on(wall, |wall| Ok(Self::Effect { wall, action: effects::EffectRoute::Reconcile, received: asking.signed(wall, Asked::EffectReconcile)?, body: asking.body() })),
        }
    }

    /// The units route of `wall`, by what its query asks: one page of the listing, a query of the kind's units, or the kind's units.
    ///
    /// # Errors
    /// `ProofMissing`; the proof's refusals; the refusals of the query.
    fn units_of(asking: &Asking<'_>, wall: Uuid) -> Result<Self, Refusal> {
        match asking.query.filter(|text| text.contains('&')) {
            Some(asked) if units_page::paged(asked) => Ok(Self::UnitsPage { wall, received: asking.signed(wall, Asked::UnitsPage)?, query: asking.query() }),
            Some(queried) => Ok(Self::UnitsQueried { wall, read: query::QueryRead::parse(asking.needed()?, wall, queried)? }),
            None => Ok(Self::UnitsOf { wall, read: wire::KindRead::units(asking.needed()?, wall, asking.query)? }),
        }
    }

    /// The dump of `wall` through the act the path names as `through`.
    ///
    /// # Errors
    /// `NumberNotWhole` for a number that is not whole or is below zero; the format's refusal; `ProofMissing`; the proof's refusals.
    fn export_dump(asking: &Asking<'_>, wall: Uuid, through: &str) -> Result<Self, Refusal> {
        let through = wire::path_number(through, 0)?;
        let format = contract::export::Format::parse(asking.query)?;
        Ok(Self::ExportDump { wall, received: asking.signed(wall, Asked::Exports)?, through, format })
    }
}
