//! What the routes of an owner's orders on a product carry on the wire.

use crate::keeper::NewKeyAnswer;
use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The body of a product's stop, of its restore and of a member's removal: the developer who orders it, the owner of the product's
    /// organization.
    OrderBody {
        developer: String => Kind::Id,
    }

    /// The body of `POST /v1/platform/products/{product}/rename`.
    RenameBody {
        developer: String => Kind::Id,
        name: String => Kind::Text("the product's new name"),
    }

    /// The answer of `POST /v1/platform/products/{product}/rename`: the product and the name it holds.
    RenameAnswer {
        product: String => Kind::Id,
        name: String => Kind::Text("the product's name"),
    }

    /// The answer of `POST /v1/platform/products/{product}/stop`: the product, stopped.
    StopAnswer {
        product: String => Kind::Id,
        state: String => Kind::Text("the product's state: stopped"),
    }

    /// The answer of `POST /v1/platform/products/{product}/restore`: the product, active, with the new keys of the developer who holds its
    /// keys, the one place their secrets are shown. A product recorded without a wall holds no key.
    RestoreAnswer {
        product: String => Kind::Id,
        state: String => Kind::Text("the product's state: active"),
        keys: Vec<NewKeyAnswer> => Kind::List(NewKeyAnswer::schema),
    }

    /// The answer of `POST /v1/platform/products/{product}/members/{member}/remove`: the product and the developer removed from it.
    RemovedAnswer {
        product: String => Kind::Id,
        developer: String => Kind::Id,
        state: String => Kind::Text("the member's state on the product: removed"),
    }
}
