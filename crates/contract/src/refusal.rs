//! Every refusal the front gives: the engine's codes passed up unchanged, and the front's own (JG1500 to JG1599), each with the HTTP
//! status of its class (ADR 0005 section 5: refused 409/403, malformed 400, unknown wall 404), and a host's gate's (`Gate*`, answered by
//! `control::gate::Turned`). JG1506 (a claim's id with no time)
//! is retired and never reused, nor is JG1570 (a second platform wall, which a customer's wall could cause); a claim's time is read by `base::id::micros`, whose refusal is the abstract unit's.
//! JG1800 to JG1819 are the token key's: an app user's sign-in through an ID token of a trusted issuer (ADR 0005:71, `serve::token`).
//! JG1623 to JG1628 are the front's own too: a product stopped and restored, its members and an invited start (ADR 0017; JG1500 to JG1599
//! are taken).
//!
//! This file is the index, and holds the list of refusals with their codes, words and statuses, which scripts/docs/facts.py reads here.

mod conversions;
mod outcome;
pub mod repeat;
mod showing;

pub use repeat::Repeat;

use crate::definitions::Refused;
use crate::service::Refusal as ServiceRefusal;
use crate::webhook::AddressRefused;
use base::refusal::Refusal as UnitRefusal;
use engine::body::refusal::Refusal as BodyRefusal;
use engine::cause::Cause;
use engine::declaration::refusal::FactRefusal;
use engine::refusal::Refusal as EngineRefusal;
use engine::words::{Said, Words};
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use unit::refusal::Refusal as KindRefusal;
use hyper::StatusCode;
use trigger::refusal::Refusal as TriggerRefusal;

/// Why the front refused a request.
#[derive(Debug)]
pub enum Refusal {
    /// The abstract unit refused an id, a time or a leaf of the request.
    Unit(UnitRefusal),
    /// The trigger unit refused the request's proof.
    Trigger(TriggerRefusal),
    /// The engine refused the bytes of a command as a command.
    Malformed(EngineRefusal),
    /// The engine failed while it served the request.
    Engine(EngineRefusal),
    /// A kind of the platform could not be made.
    Kind(KindRefusal),
    /// The platform wall's act was refused by the engine, with the engine's cause.
    Refused(Cause),
    /// The platform wall's act repeated the agent's last refused ask: the engine's cause and the transaction that first refused it.
    Repeated(Repeat),
    /// A fact declaration the front makes for its own walls was refused.
    Declaration(FactRefusal),
    /// A node the front begins on the platform wall was refused.
    Node(NodeRefusal),
    /// A record the front makes for the platform wall was refused.
    Record(RecordRefusal),
    /// The engine read a developer's signed body and it is no body (JG1700 to JG1702): the engine's own words, shown whole.
    Body(BodyRefusal),
    /// The definitions file is refused, with the line and the field it names (JG1540 to JG1559): its own refusal, shown whole.
    Definitions(Refused),
    /// The body could not be read.
    BodyUnread,
    /// The body is longer than the front reads.
    BodyTooLong,
    /// The body is not the JSON of its route.
    BodyNotJson,
    /// A field that holds bytes is not base64.
    NotBase64,
    /// No route has this method and path.
    RouteUnknown,
    /// The wall is not open in this front.
    WallUnknown,
    /// The claim was made more than 60 seconds before or after the front's time.
    ClaimOutsideWindow,
    /// The key asked more requests in this second than its environment allows.
    RequestsOverLimit,
    /// The product's database is at or over its cap, so the write is refused: the free tier's 500 MB database (HTTP 402, the
    /// server's fair-use restriction for a product over its quota).
    StorageOverLimit,
    /// The environment named is neither sandbox nor live.
    EnvironmentUnknown,
    /// The front's clock is before 1970.
    ClockBeforeEpoch,
    /// The front's clock is past the latest time an i64 of microseconds holds.
    ClockBeyondRange,
    /// A key's name could not be made from its id.
    KeyNameUnmade,
    /// The wall holds no transaction of this id.
    TransactionUnknown,
    /// A read or a platform request carries no `jowgik-proof` header.
    ProofMissing,
    /// A platform act names a developer the platform wall never started (ADR 0005 section 2).
    DeveloperNotStarted,
    /// A live key's beginning or end carries no second factor passed within 5 minutes before it (ADR 0005 section 2).
    SecondFactorRequired,
    /// The platform wall holds no product of this id.
    ProductUnknown,
    /// The wall was issued in another environment than its place asks.
    WallOfAnotherEnvironment,
    /// A replay's database could not be made or dropped.
    ReplayUnmade,
    /// The system's randomness could not be read, so no secret was made.
    RandomUnread,
    /// The replay database could not be made or dropped: the database's own error.
    ReplayDatabase(sqlx::Error),
    /// A time the front computes (a factor's distance from an act) does not fit 63 bits.
    TimeBeyondRange,
    /// The products query names no organization: it is not `organization={id}`.
    OrganizationUnnamed,
    /// The hash an act's claim signs is not 32 bytes.
    HashNotThirtyTwoBytes,
    /// The wall holds no node of this id.
    NodeUnknown,
    /// The units query names no kind: it is not `kind={name}`, or the name is not percent-encoded text.
    KindUnnamed,
    /// The wall holds no unit of this id.
    UnitUnknown,
    /// The wall holds a fact of a unit stated in a transaction that made no version of the unit.
    FactOutsideVersion,
    /// No act of the wall carried a version of a kind of this name.
    KindUnknown,
    /// A number a path names is not a whole number from 1.
    NumberNotWhole,
    /// The head store holds no head of the wall at this number: the sealer has not signed it yet, or the wall has no such commit.
    HeadUnknown,
    /// The wall holds no action of this transaction: it wrote none.
    ActionUnknown,
    /// The environment a deploy names is neither sandbox nor production.
    TargetUnknown,
    /// A deploy's act is for a wall that is neither the project nor the wall the deploy moves.
    DeployWallForeign,
    /// A deploy's step names an act, or an attribute, the file does not hold.
    StepUnknown,
    /// The product holds a live wall already.
    ProductLiveHeld,
    /// A wall's body names its founding command or its first key but not both.
    WallKeyHalf,
    /// A live or sandbox wall of a product's creation names no key: the front founds such a wall under the project once it is sealed.
    WallFoundedLater,
    /// The product holds no key the front made for this developer and environment.
    ProductKeysUnheld,
    /// A developer's secret is not `sreg_secret_` (or the older `jk_secret_`) and the base64url of its 80 bytes.
    SecretUnread,
    /// A units query filters or orders by a fact the kind does not describe.
    QueryFactNotInKind,
    /// A units query filters or orders by a sensitive fact: its value is ciphertext and is never matched.
    QueryFactSensitive,
    /// A units query's value is not of the fact's type, or its operator is not one the type allows.
    QueryValueWrong,
    /// A units query's limit is below 1 or above the bound.
    QueryLimitOutside,
    /// A units query's `after` is not a cursor this read made for this query.
    QueryCursorUnread,
    /// A units query's `contains` names a fact that is not text: no other type holds a run of characters.
    QueryContainsNotText,
    /// The live database holds no readable platform wall but holds a live wall that did not open, which may be it: no other platform
    /// is founded.
    PlatformUnreadable,
    /// The platform wall's operator secret is sealed and the key service did not open it: the engine's refusal.
    PlatformSecretUnopened(EngineRefusal),
    /// The platform wall's operator secret opened but is not the 32 bytes of a seed.
    PlatformSecretMalformed,
    /// No key row of the platform wall holds the public half of the operator's secret.
    PlatformKeyMissing,
    /// A developer's `carried` names one id, none, or the same id twice: it carries the developer's id and the organization's, two ids.
    CarriedIdsNotTwo,
    /// A product's body names its `product` id and no `project`: a carried id is for a product founded with its project wall.
    ProductCarriedWithoutProject,
    /// A product's body names a live wall, a sandbox wall or a second factor and no `project`: a product recorded without a wall founds none.
    WallsWithoutProject,
    /// The carried ids are held already by units that are not this account's developer and this name's organization.
    CarriedIdsTaken,
    /// The engine holds a product under the carried id already.
    ProductIdHeld,
    /// The developer who orders a product's delete is not the owner of the product's organization (ADR 0011).
    ProductNotOwned,
    /// The product is closing or closed: its delete is recorded, and nothing is added to it (ADR 0011).
    ProductNotActive,
    /// A wall of the product was founded by the developer's own key, which the front does not hold, so it cannot end that wall's keys:
    /// the delete is refused before any act (ADR 0011; founder, 2026-12-15: "A.").
    ProductWallOwnKeyed,
    /// A webhook endpoint's address is refused (`webhook::Address::parse`, ADR 0014; founder, 2026-12-17: "fix the security hole
    /// too"): it is not https, names a user, holds a character outside the rule, or names a loopback, private, link-local, unspecified,
    /// multicast or broadcast address.
    WebhookAddress(AddressRefused),
    /// A service file of the operations routes was not written or read (JG1900 to JG1906, `service::Refusal`): its own refusal per
    /// cause, carrying the system's error where the cause has one (docs/defects.md row 126).
    Service(ServiceRefusal),
    /// A host's gate holds as many connections as its product's cap or the host's admits, so this one was answered unread (`control::gate`).
    GateFull,
    /// The gate did not read the client's request whole within its read deadline.
    GateRequestSlow,
    /// The client closed its connection before the gate had its request whole.
    GateRequestCut,
    /// The request's head or body is longer than the gate buffers.
    GateRequestTooLong,
    /// The request's head declares a body length that is no number.
    GateRequestMalformed,
    /// The gate could not read the client's request, as the socket said.
    GateRequestUnread,
    /// The request's proof did not hold, so the gate woke nothing for it.
    GateProofUnproven,
    /// The product did not wake within the gate's deadline; its wake goes on.
    GateWakeTimedOut,
    /// The host does not hold the product its gate is for.
    GateNotOnHost,
    /// The product could not be woken, or its proof could not be checked.
    GateWakeFailed,
    /// The product woke, and the gate could not connect to its front.
    GateFrontUnreached,
    /// The product woke, and its front took no write of the request.
    GateFrontUnwritten,
    /// A sign-in names a publishable id that is no token key of the wall.
    TokenKeyUnknown,
    /// A sign-in carries no `Origin` header, so the token key's allowed origins cannot be checked.
    OriginMissing,
    /// A sign-in's `Origin` is not one of the token key's allowed origins.
    OriginNotAllowed,
    /// An ID token is not three base64url parts, or its header or its claims are not the JSON of an ID token.
    TokenMalformed,
    /// An ID token is signed by an algorithm the token key does not take: only RS256, ES256 and EdDSA, each asymmetric, are taken.
    TokenAlgorithmRefused,
    /// An ID token's `iss` is not an issuer the token key trusts.
    IssuerNotTrusted,
    /// An ID token's `aud` does not name the audience the token key holds for its issuer.
    AudienceWrong,
    /// The issuer's key set is not a JWK set, or one of its keys is not a key of its own type.
    IssuerKeysUnread,
    /// No key of the issuer's key set has the ID token's `kid`, or the token names none and the set holds more than one key.
    IssuerKeyUnknown,
    /// The issuer's key the ID token names is not of the token's algorithm.
    IssuerKeyWrongType,
    /// The ID token's signature does not hold under the issuer's key it names.
    TokenSignatureFails,
    /// The ID token's `exp` is at or before the wall's time.
    TokenExpired,
    /// The ID token's `nbf` is after the wall's time.
    TokenNotYetValid,
    /// The ID token's `nonce` is missing or is not base64url(SHA-256(the device's public key)), so it was not asked for this key.
    TokenNonceWrong,
    /// The ID token names no subject (`sub`).
    TokenSubjectMissing,
    /// The device's public key is not the 32 bytes of an Ed25519 public key.
    DeviceKeyMalformed,
    /// A trusted issuer's discovery address is not a public `https://` address (`webhook::Address`).
    IssuerDiscoveryNotHttps,
    /// The kind a token key names is no agent kind in force on the wall, does not describe both facts, or does not mark the subject's fact
    /// sensitive.
    TokenKeyKindUnfit,
    /// The front's own key for the token key is not begun on the wall, or was ended there, so it signs nobody in.
    TokenKeyNotStanding,
    /// The device's public key was begun on the wall before, for another agent, or was ended there.
    DeviceKeyUsed,
    /// The product is stopped by its owner's order: its walls take no write, and nothing is added to it, until it is restored (ADR 0017,
    /// point 1).
    ProductStopped,
    /// The product a restore names is not stopped.
    ProductNotStopped,
    /// The platform wall holds no organization of this id.
    OrganizationUnknown,
    /// The developer is no member of the product: no sandbox of it is theirs.
    MemberUnknown,
    /// The developer holds the product's own keys, so they are not removed from it.
    MemberHoldsKeys,
    /// The sandbox wall is of a member removed from the product: it is not joined again.
    MemberRemoved,
    /// The request's body was not sent whole within the front's read deadline.
    BodySlow,
}

base::coded! {
    Refusal passes [Unit = 1, Trigger = 2, Malformed = 3, Engine = 4, Kind = 5, Refused = 6, Repeated = 7, Declaration = 8, Node = 9, Record = 10, Body = 11, Definitions = 12, Service = 13]
    carries [ReplayDatabase = "JG1520", PlatformSecretUnopened = "JG1567", WebhookAddress = "JG1579"]
    BodyUnread = "JG1500",
    BodyTooLong = "JG1501",
    BodyNotJson = "JG1502",
    NotBase64 = "JG1503",
    RouteUnknown = "JG1504",
    WallUnknown = "JG1505",
    ClaimOutsideWindow = "JG1507",
    RequestsOverLimit = "JG1508",
    StorageOverLimit = "JG1594",
    EnvironmentUnknown = "JG1509",
    ClockBeforeEpoch = "JG1510",
    KeyNameUnmade = "JG1511",
    TransactionUnknown = "JG1512",
    ProofMissing = "JG1513",
    DeveloperNotStarted = "JG1514",
    SecondFactorRequired = "JG1515",
    ProductUnknown = "JG1516",
    WallOfAnotherEnvironment = "JG1517",
    ReplayUnmade = "JG1518",
    RandomUnread = "JG1519",
    TimeBeyondRange = "JG1521",
    OrganizationUnnamed = "JG1522",
    ClockBeyondRange = "JG1523",
    HashNotThirtyTwoBytes = "JG1524",
    NodeUnknown = "JG1525",
    KindUnnamed = "JG1526",
    UnitUnknown = "JG1527",
    FactOutsideVersion = "JG1528",
    KindUnknown = "JG1529",
    NumberNotWhole = "JG1530",
    HeadUnknown = "JG1531",
    ActionUnknown = "JG1532",
    TargetUnknown = "JG1533",
    DeployWallForeign = "JG1534",
    StepUnknown = "JG1535",
    ProductLiveHeld = "JG1536",
    WallKeyHalf = "JG1537",
    WallFoundedLater = "JG1538",
    ProductKeysUnheld = "JG1539",
    SecretUnread = "JG1560",
    QueryFactNotInKind = "JG1561",
    QueryFactSensitive = "JG1562",
    QueryValueWrong = "JG1563",
    QueryLimitOutside = "JG1564",
    QueryCursorUnread = "JG1565",
    QueryContainsNotText = "JG1595",
    PlatformUnreadable = "JG1566",
    PlatformSecretMalformed = "JG1568",
    PlatformKeyMissing = "JG1569",
    CarriedIdsNotTwo = "JG1571",
    ProductCarriedWithoutProject = "JG1572",
    WallsWithoutProject = "JG1573",
    CarriedIdsTaken = "JG1574",
    ProductIdHeld = "JG1575",
    ProductNotOwned = "JG1576",
    ProductNotActive = "JG1577",
    ProductWallOwnKeyed = "JG1578",
    GateNotOnHost = "JG1580",
    GateFrontUnreached = "JG1582",
    GateFrontUnwritten = "JG1583",
    GateWakeFailed = "JG1584",
    GateWakeTimedOut = "JG1585",
    GateRequestSlow = "JG1586",
    GateProofUnproven = "JG1587",
    GateRequestCut = "JG1588",
    GateRequestTooLong = "JG1589",
    GateFull = "JG1596",
    GateRequestMalformed = "JG1597",
    GateRequestUnread = "JG1598",
    TokenKeyUnknown = "JG1800",
    OriginMissing = "JG1801",
    OriginNotAllowed = "JG1802",
    TokenMalformed = "JG1803",
    TokenAlgorithmRefused = "JG1804",
    IssuerNotTrusted = "JG1805",
    AudienceWrong = "JG1806",
    IssuerKeysUnread = "JG1807",
    IssuerKeyUnknown = "JG1808",
    IssuerKeyWrongType = "JG1809",
    TokenSignatureFails = "JG1810",
    TokenExpired = "JG1811",
    TokenNotYetValid = "JG1812",
    TokenNonceWrong = "JG1813",
    TokenSubjectMissing = "JG1814",
    DeviceKeyMalformed = "JG1815",
    IssuerDiscoveryNotHttps = "JG1816",
    TokenKeyKindUnfit = "JG1817",
    TokenKeyNotStanding = "JG1818",
    DeviceKeyUsed = "JG1819",
    ProductStopped = "JG1623",
    ProductNotStopped = "JG1624",
    OrganizationUnknown = "JG1625",
    MemberUnknown = "JG1626",
    MemberHoldsKeys = "JG1627",
    MemberRemoved = "JG1628",
    BodySlow = "JG1599",
}

impl Refusal {
    /// What the refusal says and the next step, beside its code: the front's own refusals carry their words here; one that passes a
    /// lower unit's refusal up whole shows that unit's words, written beside its own code (`Said::Passed`).
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(_) | Self::Trigger(_) | Self::Malformed(_) | Self::Engine(_) | Self::Kind(_) | Self::Refused(_) | Self::Repeated(_) | Self::Declaration(_) | Self::Node(_) | Self::Record(_) => Said::Passed,
            Self::Body(body) => Said::Own(body.words()),
            Self::Service(service) => Said::Own(service.words()),
            Self::Definitions(_) => Said::Passed,
            Self::BodyUnread => Said::Own(Words::new("The request's body could not be read.", "Send the request again with its whole body.")),
            Self::BodyTooLong => Said::Own(Words::new("The request's body is longer than the front reads.", "Send a body of at most 1,048,576 bytes.")),
            Self::BodyNotJson => Said::Own(Words::new("The request's body is not the JSON its route takes.", "Send the JSON the contract shows for the route (GET /v1/contract).")),
            Self::NotBase64 => Said::Own(Words::new("A field that holds bytes is not base64.", "Send the bytes as base64 text, or send the act's body as JSON.")),
            Self::RouteUnknown => Said::Own(Words::new("No route has this method and path.", "Read the routes from GET /v1/contract.")),
            Self::WallUnknown => Said::Own(Words::new("The organization is not open in this front.", "Check the organization's id, and that it was founded in this environment.")),
            Self::ClaimOutsideWindow => Said::Own(Words::new("The claim was made more than 60 seconds before or after the front's time.", "Make the claim again now and sign it again; check the clock of the signing machine.")),
            Self::RequestsOverLimit => Said::Own(Words::new("The key asked more requests in this second than its environment allows.", "Wait a second and send the request again.")),
            Self::StorageOverLimit => Said::Own(Words::new("The product's database is at or over its cap, so the write is refused.", "Read or remove data until the database is under its cap; the free tier holds 500 MB.")),
            Self::EnvironmentUnknown => Said::Own(Words::new("The environment named is neither sandbox nor live.", "Name sandbox or live.")),
            Self::ClockBeforeEpoch => Said::Own(Words::new("The front's clock is before 1970.", "Report it to the operator of the front.")),
            Self::KeyNameUnmade => Said::Own(Words::new("A key's name could not be made from its id.", "Report it to the operator of the front.")),
            Self::TransactionUnknown => Said::Own(Words::new("The organization holds no transaction of this id.", "Check the transaction's id, which an act's reply gave.")),
            Self::ProofMissing => Said::Own(Words::new("A read or a platform request carries no jowgik-proof header.", "Send the proof of the claim in the jowgik-proof header.")),
            Self::DeveloperNotStarted => Said::Own(Words::new("The platform never started this developer.", "Start the developer first (POST /v1/platform/developer).")),
            Self::SecondFactorRequired => Said::Own(Words::new("A live key's beginning or end needs a second factor passed within 5 minutes before it.", "Pass the second factor at the portal and send the act again with its word.")),
            Self::ProductUnknown => Said::Own(Words::new("The platform holds no product of this id.", "Check the product's id.")),
            Self::WallOfAnotherEnvironment => Said::Own(Words::new("The organization was issued in another environment than its place asks.", "Use the sandbox's walls in the sandbox and the live walls in live.")),
            Self::ReplayUnmade => Said::Own(Words::new("A replay's database could not be made or dropped.", "Try the replay again; report it to the operator of the front if it repeats.")),
            Self::RandomUnread => Said::Own(Words::new("The system's randomness could not be read, so no secret was made.", "Report it to the operator of the front.")),
            Self::ReplayDatabase(_) => Said::Own(Words::new("The replay database could not be made or dropped: the database refused.", "Try the replay again; report it to the operator of the front if it repeats.")),
            Self::TimeBeyondRange => Said::Own(Words::new("A time the front computes does not fit 63 bits.", "Check the times the request names.")),
            Self::OrganizationUnnamed => Said::Own(Words::new("The products query names no organization.", "Send organization={id} as the only query.")),
            Self::ClockBeyondRange => Said::Own(Words::new("The front's clock is past the latest time an i64 of microseconds holds.", "Report it to the operator of the front.")),
            Self::HashNotThirtyTwoBytes => Said::Own(Words::new("The hash the act's claim signs is not 32 bytes.", "Send the hash of the body's exact bytes as 32 bytes in base64.")),
            Self::NodeUnknown => Said::Own(Words::new("The organization holds no node of this id.", "Check the node's id, which the act that began it named.")),
            Self::KindUnnamed => Said::Own(Words::new("The units query names no kind.", "Send kind={name} as the only query, the name percent-encoded.")),
            Self::UnitUnknown => Said::Own(Words::new("The organization holds no unit of this id.", "Check the unit's id, which the act that started it named.")),
            Self::KindUnknown => Said::Own(Words::new("The organization holds no kind of this name.", "Check the kind's name, which the act that declared it named; GET /v1/walls/{wall}/kinds lists them.")),
            Self::NumberNotWhole => Said::Own(Words::new("A number in the path is not a whole number from 1.", "Name the commit's number as digits, from 1.")),
            Self::HeadUnknown => Said::Own(Words::new("The head store holds no head of the organization at this number.", "Ask a number the sealer has signed; a commit is signed a little after it is made, so ask again shortly.")),
            Self::ActionUnknown => Said::Own(Words::new("The organization holds no action of this transaction.", "Check the transaction's id: only an applied act wrote an action.")),
            Self::TargetUnknown => Said::Own(Words::new("The environment a deploy names is neither sandbox nor production.", "Name sandbox or production.")),
            Self::DeployWallForeign => Said::Own(Words::new("An act of the deploy is for a wall that is neither the project nor the wall the deploy moves.", "Sign each act of the deploy for the project's wall or the wall the deploy names.")),
            Self::StepUnknown => Said::Own(Words::new("A deploy's step names an act, or an attribute, the file does not hold.", "Send the steps the deploy's answer gave, with the file it was asked of.")),
            Self::ProductLiveHeld => Said::Own(Words::new("The product holds a live wall already.", "A product has one live wall: use it, or make another product.")),
            Self::WallKeyHalf => Said::Own(Words::new("A wall's body names its founding command or its first key but not both.", "Send both, signed by your own key, or neither, so the front founds the wall and begins your key on it.")),
            Self::WallFoundedLater => Said::Own(Words::new("A live or sandbox wall of a product's creation names no key.", "Make the product with its project wall alone, then found the live wall (POST /v1/platform/products/{product}/live) or your sandbox wall (POST /v1/platform/products/{product}/members) once the project is sealed.")),
            Self::ProductKeysUnheld => Said::Own(Words::new("The product holds no key the front made for this developer and environment.", "Make the product with a project wall that sends no key, so the front makes your keys, or send the founding signed by your own key.")),
            Self::SecretUnread => Said::Own(Words::new("A developer's secret is not sreg_secret_ (or the older jk_secret_) and the base64url of its 80 bytes.", "Use the secret as the creation's reply gave it, whole.")),
            Self::CarriedIdsNotTwo => Said::Own(Words::new("A developer's carried ids are not two: the developer's id and the organization's.", "Send both ids under carried, two different ids, or send no carried so the platform wall issues them.")),
            Self::ProductCarriedWithoutProject => Said::Own(Words::new("A product's body names its product id and no project.", "Send the project wall's founding with the product id, or send neither to record the product without a wall.")),
            Self::WallsWithoutProject => Said::Own(Words::new("A product's body names a live wall, a sandbox wall or a second factor and no project.", "Send the project wall's founding, or leave the others out so the product is recorded without a wall.")),
            Self::CarriedIdsTaken => Said::Own(Words::new("The carried ids are held by other units: another account's developer, another name's organization, or a unit of another kind.", "Send the ids the platform wall issued for this account and this organization's name, or the same account and name the ids were started with.")),
            Self::ProductIdHeld => Said::Own(Words::new("The engine holds a product under this id already.", "Read the product (GET /v1/platform/products), and add its live wall or members; a product is started under its id once.")),
            Self::ProductNotOwned => Said::Own(Words::new("The developer is not the owner of the product's organization.", "Ask the organization's owner to give the order.")),
            Self::ProductNotActive => Said::Own(Words::new("The product is closing or closed: its delete is recorded.", "Make another product; a deleted product's name is free.")),
            Self::ProductWallOwnKeyed => Said::Own(Words::new("A wall of the product was founded by your own key, which the front does not hold, so it cannot end that wall's keys.", "Nothing of the product was changed; the order takes only walls the front founded.")),
            Self::GateFull => Said::Own(Words::new("The product's gate holds as many connections as it admits, so the request was not read.", "Send the request again after the Retry-After seconds.")),
            Self::GateRequestSlow => Said::Own(Words::new("The request was not sent whole within the gate's read deadline, so it was not served.", "Send the request again, whole, without a pause between its bytes.")),
            Self::GateRequestCut => Said::Own(Words::new("The connection closed before the request was whole, so it was not served.", "Send the request again and keep the connection open until the answer comes.")),
            Self::GateRequestTooLong => Said::Own(Words::new("The request's head or body is longer than the gate reads.", "Send a head of at most 65,536 bytes and a body of at most 1,048,576 bytes.")),
            Self::GateRequestMalformed => Said::Own(Words::new("The request's content-length is not a number.", "Send content-length as a whole number of bytes.")),
            Self::GateRequestUnread => Said::Own(Words::new("The gate could not read the request from its connection.", "Send the request again on a new connection.")),
            Self::GateProofUnproven => Said::Own(Words::new("The request's proof did not hold, so nothing was woken for it.", "Sign the request with a key the organization holds, and send it again with its jowgik-proof header.")),
            Self::GateWakeTimedOut => Said::Own(Words::new("The product did not wake within the gate's deadline; its wake goes on.", "Send the request again after the Retry-After seconds.")),
            Self::GateNotOnHost => Said::Own(Words::new("The host does not hold the product its gate is for.", "Send the request again after the Retry-After seconds; report it to the operator of the host if it repeats.")),
            Self::GateWakeFailed => Said::Own(Words::new("The product could not be woken.", "Send the request again after the Retry-After seconds; report it to the operator of the host if it repeats.")),
            Self::GateFrontUnreached => Said::Own(Words::new("The product woke, but the gate could not connect to its front.", "Send the request again after the Retry-After seconds; report it to the operator of the host if it repeats.")),
            Self::GateFrontUnwritten => Said::Own(Words::new("The product woke, but its front took no write of the request.", "Send the request again after the Retry-After seconds; report it to the operator of the host if it repeats.")),
            Self::QueryFactNotInKind => Said::Own(Words::new("A units query names a fact the kind does not describe.", "Name a fact of the kind: GET /v1/walls/{wall}/kinds lists the kind's facts.")),
            Self::QueryFactSensitive => Said::Own(Words::new("A units query names a sensitive fact; its value is ciphertext and is never matched.", "Filter and order by a fact that is not sensitive.")),
            Self::QueryValueWrong => Said::Own(Words::new("A units query's value is not of the fact's type, or its operator is not one the type allows.", "Send a value of the fact's type; range operators are for number, amount and time only.")),
            Self::QueryLimitOutside => Said::Own(Words::new("A units query's limit is below 1 or above 100.", "Send a limit from 1 to 100.")),
            Self::QueryCursorUnread => Said::Own(Words::new("A units query's after is not a cursor this read gave for this query.", "Send the next the last page gave, with the same kind, filters and order.")),
            Self::QueryContainsNotText => Said::Own(Words::new("A units query's contains names a fact that is not text.", "Use contains on a text fact; filter a number, amount, time or yes or no with eq or a range.")),
            Self::PlatformUnreadable => Said::Own(Words::new("The live database holds no readable platform wall, and a live wall did not open, which may be the platform.", "Restore the key of the wall that did not open (the refusal at start names it), then start the front again; no second platform is founded.")),
            Self::PlatformSecretUnopened(_) => Said::Own(Words::new("The platform wall's operator secret is sealed and the key service did not open it.", "Restore the platform wall's key in the key service, then start the front again; no second platform is founded.")),
            Self::PlatformSecretMalformed => Said::Own(Words::new("The platform wall's operator secret opened but is not the 32 bytes of a seed.", "Report it to the operator of the front: the record is not whole.")),
            Self::PlatformKeyMissing => Said::Own(Words::new("No key of the platform wall holds the public half of the operator's secret.", "Report it to the operator of the front: the record is not whole.")),
            Self::FactOutsideVersion => Said::Own(Words::new("The organization holds a fact of a unit stated in a transaction that made no version of it.", "Report it to the operator of the front: the record is not whole.")),
            Self::WebhookAddress(_) => Said::Own(Words::new("The webhook's address is refused: it is not https, names a user, holds a character other than letters, digits, dots and hyphens in its host, or names a loopback, private, link-local, unspecified, multicast or broadcast address.", "Register a public https address, such as https://hooks.example.com/webhooks; the cause names the fault.")),
            Self::TokenKeyUnknown => Said::Own(Words::new("The publishable id is no token key of this organization.", "Send the publishable id of a token key the organization holds.")),
            Self::OriginMissing => Said::Own(Words::new("The sign-in carries no Origin header.", "Sign in from a browser page, which sends its Origin.")),
            Self::OriginNotAllowed => Said::Own(Words::new("The page's origin is not one the token key allows.", "Add the origin to the token key's allowed origins, or sign in from an allowed one.")),
            Self::TokenMalformed => Said::Own(Words::new("The ID token is not three base64url parts holding the JSON of an ID token.", "Send the ID token your issuer gave, whole.")),
            Self::TokenAlgorithmRefused => Said::Own(Words::new("The ID token is signed by an algorithm the token key does not take.", "Have your issuer sign ID tokens with RS256, ES256 or EdDSA.")),
            Self::IssuerNotTrusted => Said::Own(Words::new("The ID token's issuer is not one the token key trusts.", "Add the issuer to the token key's trusted issuers, or sign in through a trusted one.")),
            Self::AudienceWrong => Said::Own(Words::new("The ID token's audience is not the one the token key holds for its issuer.", "Ask the issuer for a token for the client id the token key names.")),
            Self::IssuerKeysUnread => Said::Own(Words::new("The issuer's key set is not a JWK set the front can read.", "Check the issuer's jwks_uri answers a JWK set of RSA, P-256 or Ed25519 keys.")),
            Self::IssuerKeyUnknown => Said::Own(Words::new("No key of the issuer's key set is the one the ID token names.", "Ask the issuer for a new token; its keys may have turned.")),
            Self::IssuerKeyWrongType => Said::Own(Words::new("The issuer's key the ID token names is not of the token's algorithm.", "Ask the issuer for a new token.")),
            Self::TokenSignatureFails => Said::Own(Words::new("The ID token's signature does not hold under the issuer's key.", "Send the ID token as the issuer gave it.")),
            Self::TokenExpired => Said::Own(Words::new("The ID token has expired.", "Ask the issuer for a new token and sign in again.")),
            Self::TokenNotYetValid => Said::Own(Words::new("The ID token is not valid yet.", "Check the clock of the issuer, then sign in again.")),
            Self::TokenNonceWrong => Said::Own(Words::new("The ID token's nonce is not the base64url SHA-256 of the device's public key.", "Ask the issuer for a token whose nonce is base64url(SHA-256(public key)) of the key you send.")),
            Self::TokenSubjectMissing => Said::Own(Words::new("The ID token names no subject.", "Ask the issuer for an ID token with its sub claim.")),
            Self::DeviceKeyMalformed => Said::Own(Words::new("The device's public key is not the 32 bytes of an Ed25519 key.", "Send the 32 public bytes of the Ed25519 key the browser made, in base64.")),
            Self::IssuerDiscoveryNotHttps => Said::Own(Words::new("A trusted issuer's discovery address is not a public https address.", "Name the issuer's discovery document by its public https address.")),
            Self::TokenKeyKindUnfit => Said::Own(Words::new("The token key's kind is no agent kind in force here that describes both facts and marks the subject's fact sensitive.", "Deploy an agent kind with a fact for the issuer and a sensitive fact for the subject, and name it.")),
            Self::TokenKeyNotStanding => Said::Own(Words::new("The token key's own key is not begun in this organization, or was ended.", "Start the token key's agent, give it the grants Start, Join and BeginKey, join it to each role, then begin its key; GET /v1/walls/{wall}/token-keys names them.")),
            Self::DeviceKeyUsed => Said::Own(Words::new("The device's key was used here before, by another agent, or it was ended.", "Make a new key on the device, ask the issuer for a token for it, and sign in again.")),
            Self::ProductStopped => Said::Own(Words::new("The product is stopped by its owner.", "Ask the organization's owner to restore the product in the console.")),
            Self::ProductNotStopped => Said::Own(Words::new("The product is not stopped, so there is nothing to restore.", "Use the product; order a new key in the console when its secret was not read.")),
            Self::OrganizationUnknown => Said::Own(Words::new("The platform holds no organization of this id.", "Check the organization's id, which its first developer's start answered.")),
            Self::MemberUnknown => Said::Own(Words::new("The developer is no member of the product.", "Check the developer's id and the product's.")),
            Self::MemberHoldsKeys => Said::Own(Words::new("The developer holds the product's own keys, so they are not removed from it.", "Stop or delete the product, or end its keys one by one.")),
            Self::MemberRemoved => Said::Own(Words::new("The sandbox wall is of a member removed from the product.", "Ask for a new sandbox wall in the console and join with it.")),
            Self::BodySlow => Said::Own(Words::new("The request's body was not sent whole within the front's read deadline, so it was not served.", "Send the request again, whole, without a pause between its bytes.")),
        }
    }

    /// The HTTP status of the refusal's class.
    #[must_use]
    pub const fn status(&self) -> StatusCode {
        match self {
            Self::Unit(_) | Self::Malformed(_) | Self::Body(_) | Self::Definitions(_) | Self::BodyUnread | Self::BodyTooLong | Self::BodyNotJson | Self::NotBase64 | Self::EnvironmentUnknown | Self::ProofMissing | Self::TimeBeyondRange | Self::OrganizationUnnamed | Self::HashNotThirtyTwoBytes | Self::KindUnnamed | Self::NumberNotWhole | Self::TargetUnknown | Self::DeployWallForeign | Self::StepUnknown | Self::WallKeyHalf | Self::WallFoundedLater | Self::SecretUnread | Self::QueryFactNotInKind | Self::QueryFactSensitive | Self::QueryValueWrong | Self::QueryLimitOutside | Self::QueryCursorUnread | Self::QueryContainsNotText | Self::CarriedIdsNotTwo | Self::ProductCarriedWithoutProject | Self::WallsWithoutProject | Self::WebhookAddress(_) | Self::GateRequestCut | Self::GateRequestTooLong | Self::GateRequestMalformed | Self::GateRequestUnread | Self::OriginMissing | Self::TokenMalformed | Self::TokenSubjectMissing | Self::DeviceKeyMalformed | Self::IssuerDiscoveryNotHttps => StatusCode::BAD_REQUEST,
            Self::Trigger(_) | Self::ClaimOutsideWindow | Self::DeveloperNotStarted | Self::SecondFactorRequired | Self::ProductNotOwned | Self::GateProofUnproven => StatusCode::FORBIDDEN,
            // The client's own request did not arrive whole within the gate's read deadline.
            Self::GateRequestSlow => StatusCode::REQUEST_TIMEOUT,
            // The same at a front no gate stands before.
            Self::BodySlow => StatusCode::REQUEST_TIMEOUT,
            // The gate asks the client to come again: a cap with no room, a wake past its deadline or one that failed, a front not reached.
            Self::GateFull | Self::GateWakeTimedOut | Self::GateNotOnHost | Self::GateWakeFailed | Self::GateFrontUnreached | Self::GateFrontUnwritten => StatusCode::SERVICE_UNAVAILABLE,
            // An app user's sign-in that the token key or the issuer's key does not admit (ADR 0005:71).
            Self::OriginNotAllowed | Self::TokenAlgorithmRefused | Self::IssuerNotTrusted | Self::AudienceWrong | Self::IssuerKeyUnknown | Self::IssuerKeyWrongType | Self::TokenSignatureFails | Self::TokenExpired | Self::TokenNotYetValid | Self::TokenNonceWrong => StatusCode::FORBIDDEN,
            Self::TokenKeyUnknown => StatusCode::NOT_FOUND,
            Self::TokenKeyKindUnfit => StatusCode::BAD_REQUEST,
            Self::TokenKeyNotStanding => StatusCode::FORBIDDEN,
            Self::DeviceKeyUsed => StatusCode::CONFLICT,
            // The issuer's own answer could not be read: the upstream's fault, not the caller's.
            Self::IssuerKeysUnread => StatusCode::BAD_GATEWAY,
            Self::Refused(_) | Self::Repeated(_) | Self::WallOfAnotherEnvironment | Self::ProductLiveHeld | Self::ProductKeysUnheld | Self::CarriedIdsTaken | Self::ProductIdHeld | Self::ProductNotActive | Self::ProductWallOwnKeyed => StatusCode::CONFLICT,
            Self::RouteUnknown | Self::WallUnknown | Self::TransactionUnknown | Self::ProductUnknown | Self::NodeUnknown | Self::UnitUnknown | Self::KindUnknown | Self::HeadUnknown | Self::ActionUnknown => StatusCode::NOT_FOUND,
            // A product stopped by its owner, and its members (ADR 0017).
            Self::ProductStopped | Self::ProductNotStopped | Self::MemberHoldsKeys | Self::MemberRemoved => StatusCode::CONFLICT,
            Self::OrganizationUnknown | Self::MemberUnknown => StatusCode::NOT_FOUND,
            Self::RequestsOverLimit => StatusCode::TOO_MANY_REQUESTS,
            // The server's fair-use restriction for a product over its free database quota (Supabase's HTTP 402).
            Self::StorageOverLimit => StatusCode::PAYMENT_REQUIRED,
            // A read by an agent holding no read grant is forbidden, not a failure of the engine: the node unit's `NotGranted`.
            Self::Node(NodeRefusal::NotGranted) => StatusCode::FORBIDDEN,
            Self::Engine(_) | Self::Service(_) | Self::Kind(_) | Self::Declaration(_) | Self::Node(_) | Self::Record(_) | Self::ClockBeforeEpoch | Self::ClockBeyondRange | Self::KeyNameUnmade | Self::FactOutsideVersion | Self::ReplayUnmade | Self::ReplayDatabase(_) | Self::RandomUnread | Self::PlatformUnreadable |Self::PlatformSecretUnopened(_) | Self::PlatformSecretMalformed | Self::PlatformKeyMissing => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
