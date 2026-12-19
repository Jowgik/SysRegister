//! The attribute ids the front itself states (ADR 0005 section 1): the state attribute and the platform wall's own, each a version 7
//! id fixed at compile time. They live with the wire contract because a name's one reading (`names::name_of`) and the platform's own
//! declarations both name them; the platform wall's rules and acts read them from here, so no second list of the same ids stands.

use base::id::Uuid;

/// A developer's account at the portal.
pub const ACCOUNT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c02);
/// An organization's or a product's name.
pub const NAME: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c03);
/// The membership node of an organization.
pub const MEMBERS: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c04);
/// The organization a product belongs to.
pub const ORGANIZATION: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c05);
/// A product's project wall.
pub const PROJECT_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c06);
/// A product's live wall.
pub const LIVE_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c07);
/// The product a sandbox belongs to.
pub const PRODUCT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c08);
/// The developer a sandbox belongs to.
pub const DEVELOPER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c09);
/// A sandbox's wall.
pub const SANDBOX_WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c0a);
