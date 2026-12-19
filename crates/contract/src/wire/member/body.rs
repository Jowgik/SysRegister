//! Is the body that joins a developer to a product.

use crate::wire::field::Kind;
use crate::wire::wall_founding::body::WallBody;
use crate::wire_types;

wire_types! {
    /// The body of `POST /v1/platform/products/{product}/members`.
    MemberBody {
        developer: String => Kind::Id,
        sandbox: WallBody => Kind::Object(WallBody::schema),
    }
}
