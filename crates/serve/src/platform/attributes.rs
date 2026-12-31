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
/// The issuer's public key a sign-in through a token key held under last (`token::KeptKey`), stated on the token key's own unit by one act
/// for each key: every key a sign-in held under is a row of this fact, and the rows before the last stay in the record.
pub(crate) const TOKEN_ISSUER_KEY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c1b);
/// The product wall a platform administration agent is of, stated on its Administration unit (ADR 0017; founder, 2026-12-21: "then C").
pub(crate) const ADMINISTERED_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c18);
/// The unit of the product wall that is its platform administration agent.
pub(crate) const ADMINISTRATION_AGENT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c19);
/// The seed of a product wall's platform administration agent's key, a sensitive fact the engine seals as it seals a keeper's.
pub(crate) const ADMINISTRATION_SECRET: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c1a);
// The ids ending 0c1c to 0c20 were the attributes of the retired `PublishableKey` kind: a platform wall founded while it stood declared
// them, so no attribute takes one of them again.
/// The plan a product was ordered on, its word (`control::plan::Plan::word`), stated on the Product unit (ADR 0023, Shape C).
pub(crate) const PRODUCT_PLAN: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c21);
/// The product's wall a webhook endpoint is registered for, stated on the endpoint's own unit, whose id is the endpoint's (ADR 0023).
pub(crate) const WEBHOOK_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c22);
/// A webhook endpoint's address, the text `contract::webhook::Address` parsed.
pub(crate) const WEBHOOK_URL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c23);
/// The id of a webhook endpoint's signing key, a unit of the product's own wall (`webhook_kind`), which holds the key's sealed seed.
pub(crate) const WEBHOOK_SIGNING_KEY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c24);
/// How many deliveries of a webhook endpoint stood before its last enable: each enable is a row of this fact, its time its act's.
pub(crate) const WEBHOOK_ENABLED_AFTER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c25);
/// Who ordered a webhook endpoint, or its last enable; an imported endpoint, whose order named nobody, states none.
pub(crate) const WEBHOOK_MAKER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c26);
/// The sandbox wall a readiness run measured, stated on the run's own unit, whose id is the run's (ADR 0023).
pub(crate) const READINESS_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c27);
/// The kind version a readiness run measured.
pub(crate) const READINESS_VERSION: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c28);
/// When a readiness run opened.
pub(crate) const READINESS_OPENED: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c29);
/// When a readiness run closed.
pub(crate) const READINESS_CLOSED: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c2a);
/// A readiness run's checks, in order, the bytes of their JSON (`ops::CheckAnswer`).
pub(crate) const READINESS_CHECKS: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c2b);
/// Who ordered a readiness run; an imported run, whose order named nobody, states none.
pub(crate) const READINESS_MAKER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c2c);
/// The wall an issue names, stated before that wall's founding act (ADR 0023).
pub(crate) const ISSUED_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c2d);
/// The environment a wall was issued in, its name on the wire (`contract::wire::Environment`).
pub(crate) const ISSUED_ENVIRONMENT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c2e);
