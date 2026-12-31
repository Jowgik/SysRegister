//! Jowgik's platform wall (ADR 0005 section 1): one wall in the live database, founded by Jowgik's operator agent when the front
//! starts, which holds for itself the kinds Developer (an Agent, states `developer` and `owner`), Organization, Membership (an
//! organization's node, its members the developers, `owner: at least 1`), Product and Sandbox, taking each into force by its own move
//! as its own project (design.md 4.7), and registers the portal's public key as a key of the operator. Every change of an
//! organization, a developer, a product or a sandbox is an act of this wall, signed by the operator after the portal's signed request
//! is proven against the wall's keys (design.md 4.5: the portal signs for developers).

mod active;
mod administration;
mod administrations;
mod admission;
pub mod among;
mod attributes;
mod closes;
mod commands;
mod declarations;
mod delete;
mod developer;
mod facts;
mod founding;
mod gate;
mod id_stated;
mod issue_held;
mod issue_stated;
mod issued;
mod issuer_keys;
pub mod keeper;
mod keeper_stated;
pub mod key_act;
mod key_ids;
mod key_product;
pub mod keys;
mod keys_held;
mod keys_stated;
pub mod kinds;
mod listing;
mod live;
mod loading;
mod member;
mod operator;
mod place_wall;
mod owner;
mod portal;
mod portal_shown;
mod product;
mod reopening;
mod sandbox;
mod sandbox_walls;
mod seed;
pub mod signup;
pub mod standing;
mod standings;
pub mod stated;
mod stated_shown;
mod text;
mod units;
pub mod wall;
mod wall_products;
mod walls;
pub mod invitation;
mod invited;
mod invited_bodies;
pub mod invited_held;
mod moving;
mod order_bodies;
mod order_reading;
pub mod orderer;
pub mod owned;
pub mod product_walls;
mod removal;
mod rename;
mod restoring;
pub mod restoring_kinds;
mod rollback;
pub mod sandbox_held;
mod stop;
mod token_keys_taken;
mod usher;
mod usher_restated;
mod usher_stated;
mod webhook_kind;

pub use among::Among;
pub use place_wall::project_wall_of_key;
pub use attributes::{
    KEEPER_SECRET, KEYHOLDER, OPERATOR_SECRET, PRODUCTION_KEY, SANDBOX_KEY, TOKEN_AGENT, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS,
    TOKEN_WALL,
};
pub use key_act::KeyAct;
pub use keys::ProductKeys;
pub use kinds::Kinds;
pub use standing::Standing;
pub use stated::Stated;
pub use wall::Platform;
pub use invitation::Invitation;
pub use invited_bodies::{InvitedAnswer, InvitedBody};
pub use order_bodies::{AdminOrderBody, OrderBody, RemovedAnswer, RenameAnswer, RenameBody, RestoreAnswer, RollbackAnswer, StopAnswer};
pub use orderer::Orderer;
pub(crate) use admission::admit;
pub(crate) use webhook_kind::{webhook_declarations, webhook_kind};
