//! Every route of the front (ADR 0005 section 5), each listed once below (`routes!`): its method and its path's segments, the
//! segments of ids named by the route's fields. From that one listing come the enum, its one exhaustive match on (method, path
//! segments) that reads a request, its method and its path; what each route carries comes from the wire's own declarations.

mod shown;

use contract::refusal::Refusal;
use serde_json::Value;

const GET: &str = "GET";
const POST: &str = "POST";
const V1: &str = "v1";
const CONTRACT: &str = "contract";
const WALLS: &str = "walls";
const FOUNDING: &str = "founding";
const ACTS: &str = "acts";
const READS: &str = "reads";
const OUTCOMES: &str = "outcomes";
const REPLAY: &str = "replay";
const DEPLOY: &str = "deploy";
const DEPLOYS: &str = "deploys";
const PLATFORM: &str = "platform";
const DEVELOPER: &str = "developer";
const PRODUCTS: &str = "products";
const MEMBERS: &str = "members";
const LIVE: &str = "live";
const NAMED: &str = "named";
const NODES: &str = "nodes";
const UNITS: &str = "units";
const VERSIONS: &str = "versions";
const KINDS: &str = "kinds";
const HEADS: &str = "heads";
const DECLARING: &str = "declaring";
const KEYS: &str = "keys";
const PLACE: &str = "place";
const END: &str = "end";
const DELETE: &str = "delete";
const USAGE: &str = "usage";
const WEBHOOKS: &str = "webhooks";
const READINESS_RUNS: &str = "readiness-runs";
const EXPORTS: &str = "exports";
const VERIFY: &str = "verify";
const TELEMETRY: &str = "telemetry";
const GRANTS: &str = "grants";
const STATEMENT: &str = "statement";
const AS_OF: &str = "as-of";
const DATED: &str = "dated";
const MEASURE_FILTER: &str = "measure";
const AT_FILTER: &str = "at";
const DATE_FILTER: &str = "date";
const OPERATIONS: &str = "operations";
const AGENT_FILTER: &str = "agent";
const CODE_FILTER: &str = "code";
const FROM_FILTER: &str = "from";
const TO_FILTER: &str = "to";
const COUNT: &str = "count";
const LIMIT: &str = "limit";
const AFTER: &str = "after";
const ORGANIZATIONS: &str = "organizations";
const DEVELOPERS: &str = "developers";
const RENAME: &str = "rename";
const STOP: &str = "stop";
const RESTORE: &str = "restore";
const REMOVE: &str = "remove";
const AGENTS: &str = "agents";
const TOKEN_KEYS: &str = "token-keys";
const SIGN_IN: &str = "sign-in";

/// The header a browser names its page's origin in, which a sign-in is admitted by.
pub(crate) const ORIGIN_HEADER: &str = "origin";

/// The header a read or a platform request carries its proof in.
pub(crate) const PROOF_HEADER: &str = "jowgik-proof";

/// The enum of routes, its reading of a request, its method and its path, from one listing: each route's method and segments,
/// a segment named by a field being the id the path holds there. A const segment is a const pattern in the match and its text in
/// the path; a field segment is a binding in the match and the field's text in the path.
macro_rules! routes {
    ($( $(#[$doc:meta])* $route:ident $({ $($field:ident),+ })? = $method:ident [$($segment:ident),+] ),+ $(,)?) => {
        /// A route and the ids its path names, as text, parsed by the route's own handler.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum Route<'a> {
            $( $(#[$doc])* $route $({ $( #[doc = concat!("The ", stringify!($field), " the path names.")] $field: &'a str ),+ })? ),+
        }

        impl<'a> Route<'a> {
            /// The route of a request's method and path.
            ///
            /// # Errors
            /// `RouteUnknown` when no route has this method and path.
            pub fn of(method: &str, path: &'a str) -> Result<Self, Refusal> {
                let segments: Vec<&'a str> = path.split('/').collect();
                match (method, segments.as_slice()) {
                    $( ($method, ["", $($segment),+]) => Ok(Self::$route $({ $($field: *$field),+ })?), )+
                    (_method, _path) => Err(Refusal::RouteUnknown),
                }
            }

            /// The route's method.
            const fn method(&self) -> &'static str {
                match self {
                    $( Self::$route $({ $($field: _),+ })? => $method, )+
                }
            }

            /// The route's path, the ids it names as they are held.
            fn path(&self) -> String {
                match self {
                    $( Self::$route $({ $($field),+ })? => ["", $($segment),+].join("/"), )+
                }
            }

            /// The route's method and path as the contract lists them, its ids as placeholders: the one name the telemetry counts a
            /// route under, whatever ids a request names.
            pub(crate) fn template(&self) -> String {
                match self {
                    $( Self::$route $({ $($field: _),+ })? => format!("{} {}", $method, Route::$route $({ $($field: concat!("{", stringify!($field), "}")),+ })?.path()), )+
                }
            }
        }

        impl Route<'static> {
            /// Every route, in the listing's order, its ids as placeholders, as the contract shows them.
            pub(crate) fn shown_all() -> Vec<Value> {
                vec![$( Route::$route $({ $($field: concat!("{", stringify!($field), "}")),+ })?.shown() ),+]
            }
        }
    };
}

routes! {
    /// `GET /v1/contract`.
    Contract = GET [V1, CONTRACT],
    /// `POST /v1/walls`.
    Walls = POST [V1, WALLS],
    /// `POST /v1/walls/{wall}/founding`.
    Founding { wall } = POST [V1, WALLS, wall, FOUNDING],
    /// `POST /v1/walls/{wall}/acts`.
    Acts { wall } = POST [V1, WALLS, wall, ACTS],
    /// `POST /v1/walls/{wall}/reads`.
    Reads { wall } = POST [V1, WALLS, wall, READS],
    /// `GET /v1/walls/{wall}/outcomes/{transaction}`.
    Outcome { wall, transaction } = GET [V1, WALLS, wall, OUTCOMES, transaction],
    /// `GET /v1/walls/{wall}/replay`.
    Replay { wall } = GET [V1, WALLS, wall, REPLAY],
    /// `POST /v1/walls/{wall}/deploy`: the wall is the project whose definitions are deployed.
    Deploy { wall } = POST [V1, WALLS, wall, DEPLOY],
    /// `GET /v1/platform`.
    Platform = GET [V1, PLATFORM],
    /// `POST /v1/platform/developer`.
    Developer = POST [V1, PLATFORM, DEVELOPER],
    /// `POST /v1/platform/products`.
    Products = POST [V1, PLATFORM, PRODUCTS],
    /// `GET /v1/platform/products?organization={id}`.
    ProductsOf = GET [V1, PLATFORM, PRODUCTS],
    /// `POST /v1/platform/products/{product}/members`.
    Members { product } = POST [V1, PLATFORM, PRODUCTS, product, MEMBERS],
    /// `POST /v1/walls/{wall}/acts/named`: an act body written with names, turned into the body the engine reads.
    NamedAct { wall } = POST [V1, WALLS, wall, ACTS, NAMED],
    /// `POST /v1/walls/{wall}/units/{unit}/named`: a unit read by fact names.
    NamedUnit { wall, unit } = POST [V1, WALLS, wall, UNITS, unit, NAMED],
    /// `POST /v1/platform/products/{product}/live`.
    Live { product } = POST [V1, PLATFORM, PRODUCTS, product, LIVE],
    /// `GET /v1/walls/{wall}/nodes/{node}/members`.
    NodeMembers { wall, node } = GET [V1, WALLS, wall, NODES, node, MEMBERS],
    /// `GET /v1/walls/{wall}/units?kind={name}`.
    UnitsOf { wall } = GET [V1, WALLS, wall, UNITS],
    /// `GET /v1/walls/{wall}/units/count`: how many units of each kind the read grant reaches.
    UnitsCount { wall } = GET [V1, WALLS, wall, UNITS, COUNT],
    /// `GET /v1/walls/{wall}/units/{unit}/versions`.
    UnitVersions { wall, unit } = GET [V1, WALLS, wall, UNITS, unit, VERSIONS],
    /// `GET /v1/walls/{wall}/kinds`.
    Kinds { wall } = GET [V1, WALLS, wall, KINDS],
    /// `GET /v1/walls/{wall}/heads/{number}`.
    Heads { wall, number } = GET [V1, WALLS, wall, HEADS, number],
    /// `GET /v1/walls/{wall}/kinds/{kind}/declaring`.
    KindDeclaring { wall, kind } = GET [V1, WALLS, wall, KINDS, kind, DECLARING],
    /// `GET /v1/keys/{key}/place`: where a developer's key signs, proven by the key.
    Place { key } = GET [V1, KEYS, key, PLACE],
    /// `POST /v1/platform/products/{product}/keys`: a new secret key of the product's keyholder.
    NewKey { product } = POST [V1, PLATFORM, PRODUCTS, product, KEYS],
    /// `GET /v1/platform/products/{product}/keys`: the product's keys, with no secret.
    KeysOf { product } = GET [V1, PLATFORM, PRODUCTS, product, KEYS],
    /// `POST /v1/platform/products/{product}/keys/{key}/end`: a key of the product ended.
    EndKey { product, key } = POST [V1, PLATFORM, PRODUCTS, product, KEYS, key, END],
    /// `POST /v1/platform/products/{product}/delete`: the product closed by its organization's owner, every key of its walls ended (ADR 0011).
    Delete { product } = POST [V1, PLATFORM, PRODUCTS, product, DELETE],
    /// `GET /v1/walls/{wall}/usage`: the wall's usage in its current UTC calendar month.
    Usage { wall } = GET [V1, WALLS, wall, USAGE],
    /// `GET /v1/walls/{wall}/acts`: one page of the wall's acts, newest first, filtered by query.
    ActsList { wall } = GET [V1, WALLS, wall, ACTS],
    /// `GET /v1/walls/{wall}/acts/count`: how many acts of a window were accepted and refused, by code.
    ActsCount { wall } = GET [V1, WALLS, wall, ACTS, COUNT],
    /// `GET /v1/walls/{wall}/webhooks`: the wall's webhook endpoints.
    WebhooksList { wall } = GET [V1, WALLS, wall, WEBHOOKS],
    /// `POST /v1/walls/{wall}/webhooks`: an endpoint added to the wall.
    WebhookAdd { wall } = POST [V1, WALLS, wall, WEBHOOKS],
    /// `GET /v1/walls/{wall}/readiness-runs`: the wall's readiness runs.
    ReadinessList { wall } = GET [V1, WALLS, wall, READINESS_RUNS],
    /// `POST /v1/walls/{wall}/readiness-runs`: a readiness run measured from the sandbox wall.
    ReadinessAdd { wall } = POST [V1, WALLS, wall, READINESS_RUNS],
    /// `POST /v1/walls/{wall}/exports`: the wall exported to plain Postgres through its last act: its tables and its dump's address.
    ExportAdd { wall } = POST [V1, WALLS, wall, EXPORTS],
    /// `GET /v1/walls/{wall}/exports/{through}`: the wall's dump to plain Postgres through one act, made when it is asked.
    ExportDump { wall, through } = GET [V1, WALLS, wall, EXPORTS, through],
    /// `POST /v1/walls/{wall}/verify`: a record or an act checked against the wall's sealed head.
    VerifyAdd { wall } = POST [V1, WALLS, wall, VERIFY],
    /// `GET /v1/walls/{wall}/deploys`: the wall's acts that carry a kind version, applied or refused (`crate::deploys`).
    Deploys { wall } = GET [V1, WALLS, wall, DEPLOYS],
    /// `GET /v1/walls/{wall}/telemetry`: what the front saw of the wall's requests since it started.
    Telemetry { wall } = GET [V1, WALLS, wall, TELEMETRY],
    /// `GET /v1/platform/telemetry`: what the front saw of every wall's requests since it started, on the portal's order.
    FrontTelemetry = GET [V1, PLATFORM, TELEMETRY],
    /// `POST /v1/platform/organizations/{organization}/developers`: an invited person started as a developer of the organization, with no
    /// organization of their own.
    Invited { organization } = POST [V1, PLATFORM, ORGANIZATIONS, organization, DEVELOPERS],
    /// `POST /v1/platform/products/{product}/rename`: the product renamed by its organization's owner.
    Rename { product } = POST [V1, PLATFORM, PRODUCTS, product, RENAME],
    /// `POST /v1/platform/products/{product}/stop`: the product stopped by its organization's owner (ADR 0017).
    Stop { product } = POST [V1, PLATFORM, PRODUCTS, product, STOP],
    /// `POST /v1/platform/products/{product}/restore`: a stopped product restored by its organization's owner, with new keys (ADR 0017).
    Restore { product } = POST [V1, PLATFORM, PRODUCTS, product, RESTORE],
    /// `POST /v1/platform/products/{product}/members/{member}/remove`: a member removed from the product by its organization's owner.
    RemoveMember { product, member } = POST [V1, PLATFORM, PRODUCTS, product, MEMBERS, member, REMOVE],
    /// `GET /v1/walls/{wall}/agents/{agent}/keys`: the keys that sign as an agent and the grants it was given.
    AgentKeys { wall, agent } = GET [V1, WALLS, wall, AGENTS, agent, KEYS],
    /// `GET /v1/walls/{wall}/units/{unit}/nodes`: one page of the nodes a unit has joined or left.
    UnitNodes { wall, unit } = GET [V1, WALLS, wall, UNITS, unit, NODES],
    /// `GET /v1/walls/{wall}/grants`: one page of the wall's grants, each with its operation and its scope as words.
    Grants { wall } = GET [V1, WALLS, wall, GRANTS],
    /// `GET /v1/walls/{wall}/kinds/{kind}/versions`: one page of a kind's versions, with the kinds it names and the kinds that name it.
    KindVersions { wall, kind } = GET [V1, WALLS, wall, KINDS, kind, VERSIONS],
    /// `GET /v1/platform/operations`: the acts of every environment over a window, a page of environments at a time, on the portal's order.
    Operations = GET [V1, PLATFORM, OPERATIONS],
    /// `POST /v1/walls/{wall}/token-keys`: a token key of the wall made, with the front's own key for it.
    TokenKeyAdd { wall } = POST [V1, WALLS, wall, TOKEN_KEYS],
    /// `GET /v1/walls/{wall}/token-keys`: the wall's token keys.
    TokenKeys { wall } = GET [V1, WALLS, wall, TOKEN_KEYS],
    /// `GET /v1/walls/{wall}/units/{unit}/statement?measure={id}&from={time}&to={time}`: a unit's holding lines in a measure over a period.
    Statement { wall, unit } = GET [V1, WALLS, wall, UNITS, unit, STATEMENT],
    /// `GET /v1/walls/{wall}/units/{unit}/as-of?at={time}`: a unit as it stood at a system time.
    AsOf { wall, unit } = GET [V1, WALLS, wall, UNITS, unit, AS_OF],
    /// `GET /v1/walls/{wall}/units/{unit}/dated?date={time}`: a unit as it stood at a business date, with its proof.
    Dated { wall, unit } = GET [V1, WALLS, wall, UNITS, unit, DATED],
    /// `POST /v1/walls/{wall}/sign-in`: an app user signed in through a token key of the wall.
    SignIn { wall } = POST [V1, WALLS, wall, SIGN_IN],
}
