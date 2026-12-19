//! What the telemetry routes answer on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// Requests of one status class.
    StatusClassAnswer {
        class: String => Kind::Text("the status class: 1xx, 2xx, 3xx, 4xx or 5xx"),
        requests: i64 => Kind::Integer("requests answered with a status of the class"),
    }

    /// One route's requests on a wall.
    RouteTelemetryAnswer {
        route: Option<String> => Kind::OptionalText("the route's method and path as the contract lists them; null for requests no route has"),
        requests: i64 => Kind::Integer("requests answered since the front started"),
        classes: Vec<StatusClassAnswer> => Kind::List(StatusClassAnswer::schema),
        over_limit as "overLimit": i64 => Kind::Integer("requests refused because their key had made its limit in the second"),
        window: i64 => Kind::Integer("the latest requests the percentiles are taken over, at most 1024"),
        p50: Option<i64> => Kind::OptionalNumber("the median time the front took, in microseconds; null for no request"),
        p95: Option<i64> => Kind::OptionalNumber("the 95th percentile of the time the front took, in microseconds; null for no request"),
        p99: Option<i64> => Kind::OptionalNumber("the 99th percentile of the time the front took, in microseconds; null for no request"),
        timeouts: i64 => Kind::Integer("requests whose body did not come within the front's read deadline, refused JG1599; a timeout at the product's gate is not among them"),
    }

    /// One key's proofs on a wall, under the agent it proved for.
    KeyTelemetryAnswer {
        key: String => Kind::Id,
        agent: String => Kind::Id,
        proven: i64 => Kind::Integer("proofs of the key that held"),
        within: i64 => Kind::Integer("requests of the key within its limit"),
        over_limit as "overLimit": i64 => Kind::Integer("requests of the key refused because it had made its limit in the second"),
        peak: i64 => Kind::Integer("the most requests of the key in one second"),
        limit: i64 => Kind::Integer("requests a second the key's environment allows"),
    }

    /// Proofs refused with one code.
    RefusedProofAnswer {
        code: String => Kind::Text("the refusal's code"),
        refused: i64 => Kind::Integer("proofs refused with the code"),
    }

    /// Requests of one client.
    ClientAnswer {
        sent: String => Kind::Text("what the request's user-agent header held: named, none or not text"),
        name: Option<String> => Kind::OptionalText("the header's text, at most 128 characters; null when it was not sent as text"),
        requests: i64 => Kind::Integer("requests of the client"),
    }

    /// One request the front answered.
    RequestAnswer {
        id: String => Kind::Id,
        at: i64 => Kind::Integer("the front's time when it answered, in microseconds"),
        method: String => Kind::Text("the request's method, at most 16 characters"),
        route: Option<String> => Kind::OptionalText("the route's method and path as the contract lists them; null for a request no route has"),
        status: i64 => Kind::Integer("the reply's HTTP status"),
        took: i64 => Kind::Integer("the time the front took to answer, in microseconds, from the request read whole to its reply"),
        agent: Option<String> => Kind::OptionalText("the agent the request's proof proved; null when no proof held"),
        key: Option<String> => Kind::OptionalText("the key the request's proof proved with; null when no proof held"),
        sent: String => Kind::Text("what the request's user-agent header held: named, none or not text"),
        client: Option<String> => Kind::OptionalText("the user-agent header's text, at most 128 characters; null when it was not sent as text"),
    }

    /// `GET /v1/walls/{wall}/telemetry`: what the front saw of a wall's requests since it started.
    WallTelemetryAnswer {
        wall: Option<String> => Kind::OptionalText("the wall the requests' proofs proved; null for the requests no proof proved"),
        routes: Vec<RouteTelemetryAnswer> => Kind::List(RouteTelemetryAnswer::schema),
        keys: Vec<KeyTelemetryAnswer> => Kind::List(KeyTelemetryAnswer::schema),
        refused_proofs as "refusedProofs": Vec<RefusedProofAnswer> => Kind::List(RefusedProofAnswer::schema),
        clients: Vec<ClientAnswer> => Kind::List(ClientAnswer::schema),
        clients_beyond as "clientsBeyond": i64 => Kind::Integer("requests of clients past the 64 names counted apart"),
        requests: Vec<RequestAnswer> => Kind::List(RequestAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/telemetry` and `GET /v1/platform/telemetry`: the front's telemetry since it started.
    TelemetryAnswer {
        since: i64 => Kind::Integer("the front's time when it started counting, in microseconds: a front started again starts empty"),
        contract: i64 => Kind::Integer("the contract version the front answers"),
        walls: Vec<WallTelemetryAnswer> => Kind::List(WallTelemetryAnswer::schema),
    }
}
