//! Which reading of a wall's acts a request asks.

/// Which reading of a wall's acts a signed acts request asks: both read the wall's record under one read tag (`Asked::Acts`), and the
/// proof's hash names the exact target, so a proof for one is no proof for the other.
#[derive(Debug)]
pub enum Listing {
    /// `GET /v1/walls/{wall}/acts`: every act, filtered by the raw query when one is given.
    Filtered(Option<String>),
    /// `GET /v1/walls/{wall}/deploys`: the acts that carry a kind version (`crate::deploys`).
    Deploys,
}
