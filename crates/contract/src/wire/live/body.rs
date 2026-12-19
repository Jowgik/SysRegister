//! Is the body that founds a product's live wall.

use crate::wire::factor::body::FactorBody;
use crate::wire::field::Kind;
use crate::wire::wall_founding::body::WallBody;
use crate::wire_types;

wire_types! {
    /// The body of `POST /v1/platform/products/{product}/live`: the developer and the live wall's founding, which moves to the
    /// project's Agent kind by the project's sealed act of it.
    LiveBody {
        developer: String => Kind::Id,
        live: WallBody => Kind::Object(WallBody::schema),
        /// The portal's word that a second factor was passed for the live wall, which a wall the front founds needs: the Production
        /// key's public half is begun on it.
        #[serde(skip_serializing_if = "Option::is_none")]
        second_factor: Option<FactorBody> => Kind::Optional(FactorBody::schema),
    }
}
