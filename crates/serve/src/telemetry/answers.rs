//! What the telemetry routes answer on the wire.

use base::limits::{TELEMETRY_CLIENT_CHARACTERS, TELEMETRY_CLIENTS, TELEMETRY_LATENCIES, TELEMETRY_METHOD_CHARACTERS};
use contract::wire::Kind;
use contract::wire_types;
use std::sync::LazyLock;

/// What a route's `window` counts.
static WINDOW: LazyLock<String> = LazyLock::new(|| format!("the latest requests the percentiles are taken over, at most {TELEMETRY_LATENCIES}"));

/// What a client's `name` holds.
static CLIENT_NAME: LazyLock<String> =
    LazyLock::new(|| format!("the header's text, at most {TELEMETRY_CLIENT_CHARACTERS} characters; null when it was not sent as text"));

/// What a request's `method` holds.
static METHOD: LazyLock<String> = LazyLock::new(|| format!("the request's method, at most {TELEMETRY_METHOD_CHARACTERS} characters"));

/// What a request's `client` holds.
static REQUEST_CLIENT: LazyLock<String> =
    LazyLock::new(|| format!("the user-agent header's text, at most {TELEMETRY_CLIENT_CHARACTERS} characters; null when it was not sent as text"));

/// What `clientsBeyond` counts.
static CLIENTS_BEYOND: LazyLock<String> = LazyLock::new(|| format!("requests of clients past the {TELEMETRY_CLIENTS} names counted apart"));

wire_types! {
    /// Requests of one status class.
    StatusClassAnswer {
        class: String => Kind::Text("the status class: 1xx, 2xx, 3xx, 4xx or 5xx"),
        requests: i64 => Kind::Integer("requests answered with a status of the class"),
    }

    /// One route's requests on a wall.
    RouteTelemetryAnswer {
        route: Option<String> => Kind::OptionalText("the route's method and path as the contract lists them; null for requests no route has or a gate timeout whose request head named no route"),
        requests: i64 => Kind::Integer("requests answered since the front started"),
        classes: Vec<StatusClassAnswer> => Kind::List(StatusClassAnswer::schema),
        over_limit as "overLimit": i64 => Kind::Integer("requests refused because their key had made its limit in the second"),
        window: i64 => Kind::Integer(&WINDOW),
        p50: Option<i64> => Kind::OptionalNumber("the median time the front took, in microseconds; null for no request"),
        p95: Option<i64> => Kind::OptionalNumber("the 95th percentile of the time the front took, in microseconds; null for no request"),
        p99: Option<i64> => Kind::OptionalNumber("the 99th percentile of the time the front took, in microseconds; null for no request"),
        timeouts: i64 => Kind::Integer("requests whose body did not come within the front's read deadline, refused JG1599, and connections the product's gate ended at a deadline; a gate timeout is counted under the route its request head named, or under no route when it named none"),
    }

    /// One key's proofs on a wall, under the agent it proved for.
    KeyTelemetryAnswer {
        key: String => Kind::Id,
        agent: String => Kind::Id,
        proven: i64 => Kind::Integer("proofs of the key that held"),
        within: i64 => Kind::Integer("requests of the key within its limit, every one when its environment states no limit"),
        over_limit as "overLimit": i64 => Kind::Integer("requests of the key refused because it had made its limit in the second"),
        peak: i64 => Kind::Integer("the most requests of the key in one second"),
        limit: Option<i64> => Kind::OptionalNumber("requests a second the key's environment allows; null when it states no limit"),
    }

    /// Proofs refused with one code.
    RefusedProofAnswer {
        code: String => Kind::Text("the refusal's code"),
        refused: i64 => Kind::Integer("proofs refused with the code"),
    }

    /// Requests of one client.
    ClientAnswer {
        sent: String => Kind::Text("what the request's user-agent header held: named, none or not text"),
        name: Option<String> => Kind::OptionalText(&CLIENT_NAME),
        requests: i64 => Kind::Integer("requests of the client"),
    }

    /// One request the front answered.
    RequestAnswer {
        id: String => Kind::Id,
        at: i64 => Kind::Integer("when the request was answered, in microseconds: for a request a proof proved, the database's time its line was kept in the wall's request log; for one no proof proved, the front's"),
        method: String => Kind::Text(&METHOD),
        route: Option<String> => Kind::OptionalText("the route's method and path as the contract lists them; null for a request no route has"),
        status: i64 => Kind::Integer("the reply's HTTP status"),
        took: i64 => Kind::Integer("the time the front took to answer, in microseconds, from the request read whole to its reply"),
        agent: Option<String> => Kind::OptionalText("the agent the request's proof proved; null when no proof held"),
        key: Option<String> => Kind::OptionalText("the key the request's proof proved with; null when no proof held"),
        sent: String => Kind::Text("what the request's user-agent header held: named, none or not text"),
        client: Option<String> => Kind::OptionalText(&REQUEST_CLIENT),
    }

    /// `GET /v1/walls/{wall}/telemetry`: what the front counted of a wall's requests since it started, and the wall's latest requests
    /// as its request log in the database holds them.
    WallTelemetryAnswer {
        wall: Option<String> => Kind::OptionalText("the wall the requests' proofs proved, or the wall a timed-out request's path names when the front holds it; null for the other requests no proof proved"),
        routes: Vec<RouteTelemetryAnswer> => Kind::List(RouteTelemetryAnswer::schema),
        keys: Vec<KeyTelemetryAnswer> => Kind::List(KeyTelemetryAnswer::schema),
        refused_proofs as "refusedProofs": Vec<RefusedProofAnswer> => Kind::List(RefusedProofAnswer::schema),
        clients: Vec<ClientAnswer> => Kind::List(ClientAnswer::schema),
        clients_beyond as "clientsBeyond": i64 => Kind::Integer(&CLIENTS_BEYOND),
        requests: Vec<RequestAnswer> => Kind::List(RequestAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/telemetry` and `GET /v1/platform/telemetry`: the front's counts since it started, and each wall's request
    /// log from the database.
    TelemetryAnswer {
        since: i64 => Kind::Integer("the front's time when it started counting, in microseconds: a front started again starts its counts empty and reads each wall's requests back from the database"),
        contract: i64 => Kind::Integer("the contract version the front answers"),
        walls: Vec<WallTelemetryAnswer> => Kind::List(WallTelemetryAnswer::schema),
    }
}
