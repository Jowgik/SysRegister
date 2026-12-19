//! What the webhook routes carry on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The body of `POST /v1/walls/{wall}/webhooks`.
    WebhookBody {
        url: String => Kind::Text("the https address deliveries are posted to"),
    }

    /// One delivery of a webhook endpoint.
    DeliveryAnswer {
        at: String => Kind::Text("ISO 8601 UTC time of the delivery"),
        outcome: String => Kind::Text("delivered or failed"),
        http_status as "httpStatus": Option<i64> => Kind::OptionalNumber("the endpoint's HTTP status, null when none answered"),
        attempts: i64 => Kind::Integer("how many attempts this delivery took"),
    }

    /// One webhook endpoint.
    WebhookAnswer {
        id: String => Kind::Id,
        url: String => Kind::Text("the endpoint address"),
        signing_key_id as "signingKeyId": String => Kind::Id,
        deliveries: Vec<DeliveryAnswer> => Kind::List(DeliveryAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/webhooks`: the wall's endpoints.
    WebhooksAnswer {
        webhooks: Vec<WebhookAnswer> => Kind::List(WebhookAnswer::schema),
    }
}
