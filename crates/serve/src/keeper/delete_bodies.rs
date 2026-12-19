//! What the delete route of a product carries on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The body of `POST /v1/platform/products/{product}/delete`: the developer who orders the delete (ADR 0011).
    DeleteBody {
        developer: String => Kind::Id,
    }

    /// The answer of `POST /v1/platform/products/{product}/delete`: the product, closed.
    DeleteAnswer {
        product: String => Kind::Id,
        state: String => Kind::Text("the product's state: closed"),
    }
}
