//! What the route that starts an invited developer carries on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The body of `POST /v1/platform/organizations/{organization}/developers`: the portal's verified account of a person who was invited
    /// to the organization the path names.
    InvitedBody {
        /// The person's account at the portal.
        account: String => Kind::Text("the invited person's account at the portal"),
        /// On a product's engine, the id to start the developer under, issued on the platform wall.
        #[serde(skip_serializing_if = "Option::is_none")]
        developer: Option<String> => Kind::OptionalId("the developer's id, issued on the platform wall"),
    }

    /// The answer of `POST /v1/platform/organizations/{organization}/developers`: the developer, the organization they joined and its
    /// membership node.
    InvitedAnswer {
        developer: String => Kind::Id,
        organization: String => Kind::Id,
        membership: String => Kind::Id,
    }
}
