//! Is the body that makes a product.

use crate::wire::factor::body::FactorBody;
use crate::wire::field::Kind;
use crate::wire::wall_founding::body::WallBody;
use crate::wire_types;

wire_types! {
    /// The body of `POST /v1/platform/products`.
    ProductBody {
        developer: String => Kind::Id,
        organization: String => Kind::Id,
        name: String => Kind::Text("the product's name"),
        /// The project wall's founding; left out, the product is recorded with its name and organization and no wall is founded (the
        /// platform wall's record of a product, whose walls its own engine founds under the same id).
        #[serde(skip_serializing_if = "Option::is_none")]
        project: Option<WallBody> => Kind::Optional(WallBody::schema),
        /// On a product's engine, the id to start the product under, issued on the platform wall; sent with `project` only.
        #[serde(skip_serializing_if = "Option::is_none")]
        product: Option<String> => Kind::OptionalId("the product's id, issued on the platform wall"),
        /// The live wall's founding; left out when the wall is founded under the project once the project's Agent kind is sealed
        /// (`POST /v1/platform/products/{product}/live`).
        #[serde(skip_serializing_if = "Option::is_none")]
        live: Option<WallBody> => Kind::Optional(WallBody::schema),
        /// The developer's sandbox wall's founding; left out when it is founded under the project once that kind is sealed
        /// (`POST /v1/platform/products/{product}/members`).
        #[serde(skip_serializing_if = "Option::is_none")]
        sandbox: Option<WallBody> => Kind::Optional(WallBody::schema),
        /// The portal's word that a second factor was passed for the project wall, which a project the front founds needs: the
        /// Production key's public half is begun on it.
        #[serde(skip_serializing_if = "Option::is_none")]
        second_factor: Option<FactorBody> => Kind::Optional(FactorBody::schema),
    }
}
