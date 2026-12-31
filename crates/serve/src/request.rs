//! What a read request carries, held as data.

use crate::listing::Listing;
use crate::route::{Sent, body};
use crate::{app_users, byname, deploy, effects, keys, query};
use base::id::Uuid;
use contract::wire::{self, Environment, Read as SignedRead};

/// A request read, not yet proven, counted or served: what its route carries, held as data and never as a future, so the frame that
/// reads a request holds no handler's future. `Front::entered` proves the proofs `proofs` names for the variant, counts each caller it
/// proved, then serves it, the only way a `Parsed` is answered (ADR 0005 section 6).
#[derive(Debug)]
pub enum Parsed {
    /// The contract.
    Contract,
    /// A wall asked for in `environment`, on the portal's order.
    Walls {
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The environment asked for.
        environment: Environment,
    },
    /// A wall's founding, on the portal's order.
    Founding {
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The wall founded.
        wall: Uuid,
        /// The founding and the environment its body names, boxed: it is the largest by far (1128 bytes) and a request is moved by
        /// value to be counted and served.
        founding: Box<wire::FoundingAsked>,
    },
    /// An act on a wall.
    Acts {
        /// The wall acted on.
        wall: Uuid,
        /// The act.
        act: wire::Act,
    },
    /// A deploy to a project's wall.
    Deploy {
        /// The project.
        project: Uuid,
        /// The deploy.
        deploy: deploy::Deploy,
    },
    /// The platform's description.
    Platform,
    /// A developer's start, its body unread until its proof is proven.
    Developer {
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Developer>,
    },
    /// A product's addition, its body unread until its proof is proven.
    Products {
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Products>,
    },
    /// The products of an organization, its query unread until its proof is proven.
    ProductsOf {
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The query.
        query: Option<String>,
    },
    /// A member's addition to a product, its body unread until its proof is proven.
    Members {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Members>,
    },
    /// A product's live wall, its body unread until its proof is proven.
    Live {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Live>,
    },
    /// A new key of a product, its body unread until its proof is proven.
    NewKey {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::NewKey>,
    },
    /// The keys of a product.
    KeysOf {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
    },
    /// The end of a product's key, its body unread until its proof is proven.
    EndKey {
        /// The product.
        product: Uuid,
        /// The key.
        key: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::EndKey>,
    },
    /// A product's delete, its body unread until its proof is proven (ADR 0011).
    Delete {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Delete>,
    },
    /// A typed effect act on a wall.
    Effect {
        /// The wall acted on.
        wall: Uuid,
        /// Which effect act.
        action: effects::EffectRoute,
        /// The signed proof of the wall's key.
        received: trigger::claim::Received,
        /// The body, unread until its proof is proven.
        body: Sent<body::EffectReserve>,
    },
    /// An act by names.
    NamedAct {
        /// The wall acted on.
        wall: Uuid,
        /// The act asked.
        asked: byname::NamedAct,
    },
    /// A unit read by names.
    NamedUnit {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: byname::NamedRead,
    },
    /// A read of facts.
    Facts {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// A replay of a wall.
    Replay {
        /// The wall replayed.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// A transaction's outcome.
    Outcome {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// A wall's kinds.
    Kinds {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// A wall's usage meters.
    Usage {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// A head of a wall.
    Heads {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: wire::NumberRead,
    },
    /// The act that declared a kind.
    KindDeclaring {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: wire::KindRead,
    },
    /// The versions of a unit.
    UnitVersions {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// The units of a kind held to a query.
    UnitsQueried {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: query::QueryRead,
    },
    /// The units of a kind.
    UnitsOf {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: wire::KindRead,
    },
    /// One page of the units of a kind.
    UnitsPage {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// How many units of each kind the reader reaches.
    UnitsCount {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// A key's place.
    Place {
        /// The ask.
        ask: keys::PlaceAsk,
    },
    /// The members of a node.
    NodeMembers {
        /// The wall read.
        wall: Uuid,
        /// The read.
        read: SignedRead,
    },
    /// A reading of the acts of a wall, signed under `Asked::Acts`: every act filtered by query, or the deploy history.
    ActsList {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// Which reading of the acts.
        listing: Listing,
    },
    /// How many acts of a window of a wall were accepted and refused.
    ActsCount {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// A wall's webhook endpoints.
    WebhooksList {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
    },
    /// An endpoint added to a wall.
    WebhookAdd {
        /// The wall changed.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::WebhookAdd>,
    },
    /// An endpoint of a wall enabled again.
    WebhookEnable {
        /// The wall changed.
        wall: Uuid,
        /// The endpoint enabled.
        endpoint: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::WebhookEnable>,
    },
    /// A wall's readiness runs.
    ReadinessList {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
    },
    /// A readiness run opened and measured.
    ReadinessAdd {
        /// The sandbox wall measured.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::ReadinessAdd>,
    },
    /// An export asked for.
    ExportAdd {
        /// The wall exported.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::ExportAdd>,
    },
    /// A wall's dump to plain Postgres through one act of its sequence.
    ExportDump {
        /// The wall dumped.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The act the dump is read through.
        through: i64,
        /// The format its query asks for.
        format: contract::export::Format,
    },
    /// A record or act checked against the sealed head.
    VerifyAdd {
        /// The wall checked.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::VerifyAdd>,
    },
    /// A wall's request telemetry.
    Telemetry {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
    },
    /// The front's request telemetry, every wall's, on the portal's order.
    FrontTelemetry {
        /// The portal's proof.
        received: trigger::claim::Received,
    },
    /// An invited developer's start, its body unread until its proof is proven.
    Invited {
        /// The organization they were invited to.
        organization: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Invited>,
    },
    /// A product's rename, its body unread until its proof is proven.
    Rename {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Rename>,
    },
    /// A product's stop, its body unread until its proof is proven (ADR 0017).
    Stop {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Stop>,
    },
    /// A stopped product's restore, its body unread until its proof is proven (ADR 0017).
    Restore {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::Restore>,
    },
    /// A product's stop on the order of the platform's administration, its body unread until its proof is proven (ADR 0017).
    AdminStop {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::AdminStop>,
    },
    /// A stopped product's restore on the order of the platform's administration, its body unread until its proof is proven (ADR 0017).
    AdminRestore {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::AdminRestore>,
    },
    /// A product's delete on the order of the platform's administration, its body unread until its proof is proven.
    AdminDelete {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::AdminDelete>,
    },
    /// A product's definitions rollback on the order of the platform's administration.
    AdminRollback {
        /// The product.
        product: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::AdminRollback>,
    },
    /// A member's removal from a product, its body unread until its proof is proven.
    RemoveMember {
        /// The product.
        product: Uuid,
        /// The member.
        member: Uuid,
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::RemoveMember>,
    },
    /// The keys of an agent and the grants it was given.
    AgentKeys {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The agent.
        agent: Uuid,
    },
    /// One page of the nodes a unit has joined or left.
    UnitNodes {
        /// The wall read.
        wall: Uuid,
        /// The unit.
        unit: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// One page of a wall's grants.
    Grants {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// One page of a kind's versions.
    KindVersions {
        /// The wall read.
        wall: Uuid,
        /// The kind's name.
        kind: String,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// A unit's statement in a measure over a period.
    Statement {
        /// The wall read.
        wall: Uuid,
        /// The unit.
        unit: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// A unit as it stood at a system time.
    AsOf {
        /// The wall read.
        wall: Uuid,
        /// The unit.
        unit: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// A unit as it stood at a business date.
    Dated {
        /// The wall read.
        wall: Uuid,
        /// The unit.
        unit: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The raw query.
        query: Option<String>,
    },
    /// A graph read: one query tree over the wall (ADR 0019).
    Graph {
        /// The wall read.
        wall: Uuid,
        /// The proof, over the body's exact bytes.
        received: trigger::claim::Received,
        /// The body, the query tree, unread until the proof is proven.
        body: Sent<body::Graph>,
    },
    /// The acts of one page of the environments over a window, on the portal's order.
    Operations {
        /// The portal's proof.
        received: trigger::claim::Received,
        /// The query, unread until the proof is proven.
        query: Option<String>,
    },
    /// A token key asked for, its body unread until its proof is proven.
    TokenKeyAdd {
        /// The wall the token key is of.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::TokenKeyAdd>,
    },
    /// A wall's token keys.
    TokenKeys {
        /// The wall read.
        wall: Uuid,
        /// The proof.
        received: trigger::claim::Received,
    },
    /// New settings asked for a wall's token key, its body unread until its proof is proven.
    TokenKeySettings {
        /// The wall the token key is of.
        wall: Uuid,
        /// The token key's publishable id.
        publishable: Uuid,
        /// The proof.
        received: trigger::claim::Received,
        /// The body.
        body: Sent<body::TokenKeySettings>,
    },
    /// An app user's sign-in, whose proof is its ID token.
    SignIn {
        /// The wall signed in to.
        wall: Uuid,
        /// The sign-in and the page it came from.
        ask: app_users::SignInAsk,
    },
}
