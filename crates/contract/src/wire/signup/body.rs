//! Is the body that starts a developer.

use crate::wire::field::Kind;
use crate::wire_types;

wire_types! {
    /// `POST /v1/platform/developer`: the portal's verified account and the organization the developer names.
    Start {
        /// The developer's account at the portal.
        account: String => Kind::Text("the developer's account at the portal"),
        /// The organization's name.
        organization: String => Kind::Text("the organization's name"),
        /// On a product's engine, the ids to start the developer and the organization under: both, issued on the platform wall.
        #[serde(skip_serializing_if = "Option::is_none")]
        carried: Option<CarriedBody> => Kind::Optional(CarriedBody::schema),
    }

    /// The ids a developer's start carries: the developer's and the organization's. Both are sent, or the body is refused.
    CarriedBody {
        #[serde(skip_serializing_if = "Option::is_none")]
        developer: Option<String> => Kind::OptionalId("the developer's id, issued on the platform wall"),
        #[serde(skip_serializing_if = "Option::is_none")]
        organization: Option<String> => Kind::OptionalId("the organization's id, issued on the platform wall"),
    }
}
