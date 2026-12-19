//! The ids of the attributes only the platform wall states.

use base::id::Uuid;

/// The operator's secret, a sensitive fact of the Operator unit: the engine seals it, the key service holds its key, and the record
/// holds only the ciphertext. The one fact that makes a wall the platform wall, stated last in the platform's founding.
pub const OPERATOR_SECRET: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c0b);
/// The id of a Sandbox key the front made for a product's developer, stated on the key's own unit with the product it is of.
pub const SANDBOX_KEY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c0c);
/// The id of a Production key the front made for a product's developer, stated as a Sandbox key's is.
pub const PRODUCTION_KEY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c0d);
/// The developer who holds the keys the front made for a product, stated on the product's keeper.
pub const KEYHOLDER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c0e);
/// The seed of a product's keeper (`keeper`), a sensitive fact the engine seals as it seals the operator's secret.
pub const KEEPER_SECRET: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c0f);
/// The wall a token key is of, stated on the token key's own unit (`app_users`).
pub const TOKEN_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c10);
/// A token key's publishable id, which a browser names.
pub const TOKEN_PUBLISHABLE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c11);
/// A token key's settings, the bytes of the contract's own form of them (`contract::token::AppUsersBody`).
pub const TOKEN_SETTINGS: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c12);
/// The seed of the front's own key for a token key, a sensitive fact the engine seals as it seals a keeper's.
pub const TOKEN_SECRET: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c13);
/// The agent of the token key's wall the front's key signs as.
pub const TOKEN_AGENT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c14);
/// The origin of the front's key for a token key.
pub const TOKEN_ORIGIN: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c15);
/// The id of the front's key for a token key.
pub const TOKEN_KEY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c16);
/// The agent of the wall whose signed request asked for a token key.
pub const TOKEN_MAKER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c17);
