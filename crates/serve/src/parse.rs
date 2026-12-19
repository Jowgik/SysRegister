//! A request read, by its route's one parser, into what it carries.

use crate::listing::Listing;
use crate::request::Parsed;
use crate::{app_users, byname, deploy, keys, ops, query, route, units_page};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Environment, Read as SignedRead};

impl Parsed {
    /// The request read into what it carries, per route, from its method, path, query, proof header and body: the one reading the
    /// front's server and its proof predicate both take.
    ///
    /// # Errors
    /// The route's own refusals; `ProofMissing` for a signed route that carries no proof.
    pub fn read(method: &str, path: &str, target: &str, query: Option<&str>, proof: Option<&[u8]>, body: &[u8], platform: Uuid) -> Result<Self, Refusal> {
        let needed = || proof.ok_or(Refusal::ProofMissing);
        match route::Route::of(method, path)? {
            route::Route::Contract => Ok(Self::Contract),
            route::Route::Walls => {
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Walls { received, environment: Environment::requested(body)? })
            }
            route::Route::Founding { wall } => {
                let wall = wire::path_id(wall)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                let founding = wire::FoundingAsked::parse(body)?;
                Ok(Self::Founding { received, wall, founding: Box::new(founding) })
            }
            route::Route::Acts { wall } => {
                let wall = wire::path_id(wall)?;
                let act = wire::Act::parse(body, wall, platform)?;
                Ok(Self::Acts { wall, act })
            }
            route::Route::Deploy { wall } => {
                let project = wire::path_id(wall)?;
                let deploy = deploy::Deploy::parse(body, project)?;
                Ok(Self::Deploy { project, deploy })
            }
            route::Route::Platform => Ok(Self::Platform),
            route::Route::Developer => {
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Developer { received, body: body.to_vec() })
            }
            route::Route::Products => {
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Products { received, body: body.to_vec() })
            }
            route::Route::ProductsOf => {
                let received = wire::ProofBody::platform(needed()?, platform, method, target, &[])?;
                Ok(Self::ProductsOf { received, query: query.map(String::from) })
            }
            route::Route::Members { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Members { product, received, body: body.to_vec() })
            }
            route::Route::NamedAct { wall } => {
                let wall = wire::path_id(wall)?;
                let asked = byname::NamedAct::parse(body, wall)?;
                Ok(Self::NamedAct { wall, asked })
            }
            route::Route::NamedUnit { wall, unit } => {
                let wall = wire::path_id(wall)?;
                let read = byname::NamedRead::parse(body, wall, unit)?;
                Ok(Self::NamedUnit { wall, read })
            }
            route::Route::Live { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Live { product, received, body: body.to_vec() })
            }
            route::Route::NewKey { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::NewKey { product, received, body: body.to_vec() })
            }
            route::Route::KeysOf { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, &[])?;
                Ok(Self::KeysOf { product, received })
            }
            route::Route::EndKey { product, key } => {
                let (product, key) = (wire::path_id(product)?, wire::path_id(key)?);
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::EndKey { product, key, received, body: body.to_vec() })
            }
            route::Route::Delete { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Delete { product, received, body: body.to_vec() })
            }
            route::Route::Reads { wall } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::facts(body, wall)?;
                Ok(Self::Facts { wall, read })
            }
            route::Route::Replay { wall } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::replay(needed()?, wall)?;
                Ok(Self::Replay { wall, read })
            }
            route::Route::Outcome { wall, transaction } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::outcome(needed()?, wall, transaction)?;
                Ok(Self::Outcome { wall, read })
            }
            route::Route::Kinds { wall } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::kinds(needed()?, wall)?;
                Ok(Self::Kinds { wall, read })
            }
            route::Route::Usage { wall } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::usage(needed()?, wall)?;
                Ok(Self::Usage { wall, read })
            }
            route::Route::Heads { wall, number } => {
                let wall = wire::path_id(wall)?;
                let read = wire::NumberRead::heads(needed()?, wall, number)?;
                Ok(Self::Heads { wall, read })
            }
            route::Route::KindDeclaring { wall, kind } => {
                let wall = wire::path_id(wall)?;
                let read = wire::KindRead::declaring(needed()?, wall, kind)?;
                Ok(Self::KindDeclaring { wall, read })
            }
            route::Route::UnitVersions { wall, unit } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::versions(needed()?, wall, unit)?;
                Ok(Self::UnitVersions { wall, read })
            }
            route::Route::UnitsOf { wall } => {
                let wall = wire::path_id(wall)?;
                match query.filter(|text| text.contains('&')) {
                    Some(asked) if units_page::paged(asked) => {
                        let received = ops::signed_received(needed()?, wall, wire::Asked::UnitsPage, method, target, body)?;
                        Ok(Self::UnitsPage { wall, received, query: query.map(String::from) })
                    }
                    Some(queried) => {
                        let read = query::QueryRead::parse(needed()?, wall, queried)?;
                        Ok(Self::UnitsQueried { wall, read })
                    }
                    None => {
                        let read = wire::KindRead::units(needed()?, wall, query)?;
                        Ok(Self::UnitsOf { wall, read })
                    }
                }
            }
            route::Route::UnitsCount { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::UnitCounts, method, target, body)?;
                Ok(Self::UnitsCount { wall, received, query: query.map(String::from) })
            }
            route::Route::Place { key } => {
                let ask = keys::PlaceAsk::parse(needed()?, key)?;
                Ok(Self::Place { ask })
            }
            route::Route::NodeMembers { wall, node } => {
                let wall = wire::path_id(wall)?;
                let read = SignedRead::members(needed()?, wall, node)?;
                Ok(Self::NodeMembers { wall, read })
            }
            route::Route::ActsList { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Acts, method, target, body)?;
                Ok(Self::ActsList { wall, received, listing: Listing::Filtered(query.map(String::from)) })
            }
            route::Route::Deploys { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Acts, method, target, body)?;
                Ok(Self::ActsList { wall, received, listing: Listing::Deploys })
            }
            route::Route::ActsCount { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Acts, method, target, body)?;
                Ok(Self::ActsCount { wall, received, query: query.map(String::from) })
            }
            route::Route::WebhooksList { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Webhooks, method, target, body)?;
                Ok(Self::WebhooksList { wall, received })
            }
            route::Route::WebhookAdd { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Webhooks, method, path, body)?;
                Ok(Self::WebhookAdd { wall, received, body: body.to_vec() })
            }
            route::Route::ReadinessList { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::ReadinessRuns, method, target, body)?;
                Ok(Self::ReadinessList { wall, received })
            }
            route::Route::ReadinessAdd { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::ReadinessRuns, method, path, body)?;
                Ok(Self::ReadinessAdd { wall, received, body: body.to_vec() })
            }
            route::Route::ExportAdd { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Exports, method, path, body)?;
                Ok(Self::ExportAdd { wall, received, body: body.to_vec() })
            }
            route::Route::ExportDump { wall, through } => {
                let wall = wire::path_id(wall)?;
                let through: i64 = through.parse().map_err(|_unwhole| Refusal::NumberNotWhole)?;
                if through < 0 {
                    return Err(Refusal::NumberNotWhole);
                }
                let format = contract::export::Format::parse(query)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Exports, method, target, body)?;
                Ok(Self::ExportDump { wall, received, through, format })
            }
            route::Route::VerifyAdd { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Verify, method, path, body)?;
                Ok(Self::VerifyAdd { wall, received, body: body.to_vec() })
            }
            route::Route::Telemetry { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Telemetry, method, target, body)?;
                Ok(Self::Telemetry { wall, received })
            }
            route::Route::FrontTelemetry => {
                let received = wire::ProofBody::platform(needed()?, platform, method, target, &[])?;
                Ok(Self::FrontTelemetry { received })
            }
            route::Route::Invited { organization } => {
                let organization = wire::path_id(organization)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Invited { organization, received, body: body.to_vec() })
            }
            route::Route::Rename { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Rename { product, received, body: body.to_vec() })
            }
            route::Route::Stop { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Stop { product, received, body: body.to_vec() })
            }
            route::Route::Restore { product } => {
                let product = wire::path_id(product)?;
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::Restore { product, received, body: body.to_vec() })
            }
            route::Route::RemoveMember { product, member } => {
                let (product, member) = (wire::path_id(product)?, wire::path_id(member)?);
                let received = wire::ProofBody::platform(needed()?, platform, method, target, body)?;
                Ok(Self::RemoveMember { product, member, received, body: body.to_vec() })
            }
            route::Route::AgentKeys { wall, agent } => {
                let (wall, agent) = (wire::path_id(wall)?, wire::path_id(agent)?);
                let received = ops::signed_received(needed()?, wall, wire::Asked::AgentKeys, method, target, body)?;
                Ok(Self::AgentKeys { wall, received, agent })
            }
            route::Route::UnitNodes { wall, unit } => {
                let (wall, unit) = (wire::path_id(wall)?, wire::path_id(unit)?);
                let received = ops::signed_received(needed()?, wall, wire::Asked::UnitNodes, method, target, body)?;
                Ok(Self::UnitNodes { wall, unit, received, query: query.map(String::from) })
            }
            route::Route::Grants { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::Grants, method, target, body)?;
                Ok(Self::Grants { wall, received, query: query.map(String::from) })
            }
            route::Route::KindVersions { wall, kind } => {
                let (wall, kind) = (wire::path_id(wall)?, wire::unescaped(kind)?);
                let received = ops::signed_received(needed()?, wall, wire::Asked::KindVersions, method, target, body)?;
                Ok(Self::KindVersions { wall, kind, received, query: query.map(String::from) })
            }
            route::Route::Statement { wall, unit } => {
                let (wall, unit) = (wire::path_id(wall)?, wire::path_id(unit)?);
                let received = ops::signed_received(needed()?, wall, wire::Asked::Statement, method, target, body)?;
                Ok(Self::Statement { wall, unit, received, query: query.map(String::from) })
            }
            route::Route::AsOf { wall, unit } => {
                let (wall, unit) = (wire::path_id(wall)?, wire::path_id(unit)?);
                let received = ops::signed_received(needed()?, wall, wire::Asked::AsOf, method, target, body)?;
                Ok(Self::AsOf { wall, unit, received, query: query.map(String::from) })
            }
            route::Route::Dated { wall, unit } => {
                let (wall, unit) = (wire::path_id(wall)?, wire::path_id(unit)?);
                let received = ops::signed_received(needed()?, wall, wire::Asked::Dated, method, target, body)?;
                Ok(Self::Dated { wall, unit, received, query: query.map(String::from) })
            }
            route::Route::Operations => {
                let received = wire::ProofBody::platform(needed()?, platform, method, target, &[])?;
                Ok(Self::Operations { received, query: query.map(String::from) })
            }
            route::Route::TokenKeyAdd { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::TokenKeys, method, target, body)?;
                Ok(Self::TokenKeyAdd { wall, received, body: body.to_vec() })
            }
            route::Route::TokenKeys { wall } => {
                let wall = wire::path_id(wall)?;
                let received = ops::signed_received(needed()?, wall, wire::Asked::TokenKeys, method, target, body)?;
                Ok(Self::TokenKeys { wall, received })
            }
            route::Route::SignIn { wall } => Ok(Self::SignIn { wall: wire::path_id(wall)?, ask: app_users::SignInAsk::read(body)? }),
        }
    }
}
