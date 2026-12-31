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

    /// The body of a product's stop, restore, delete and definitions rollback on the order of the platform's administration (ADR 0017,
    /// points 1 and 3): the administrator who orders it and why (design.md section 8: "recorded under the admin's own id with its
    /// reason"). The portal's proof covers the body, so the id is the one the portal signed. A body with no `admin` is an older admin
    /// console's, read as a case of its own (`Orderer::AdministrationUnnamed`).
    AdminOrderBody {
        admin: Option<String> => Kind::OptionalId("the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field"),
        reason: String => Kind::Text("why the administration orders it: an admin's order or a policy violation"),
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

    /// The answer of `POST /v1/platform/products/{product}/admin/rollback`: the product and the count of kind moves applied.
    RollbackAnswer {
        product: String => Kind::Id,
        moved: i64 => Kind::Integer("how many kind moves were applied"),
    }

    /// The answer of `POST /v1/platform/products/{product}/members/{member}/remove`: the product and the developer removed from it.
    RemovedAnswer {
        product: String => Kind::Id,
        developer: String => Kind::Id,
        state: String => Kind::Text("the member's state on the product: removed"),
    }
}
