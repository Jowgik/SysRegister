//! Reads the organization a query names.

use crate::refusal::Refusal;
use base::id::{self, Uuid};

/// The one query a route takes: the organization whose products are listed.
pub const ORGANIZATION: &str = "organization";

/// The organization of `GET /v1/platform/products?organization={id}`: a query of that one pair.
///
/// # Errors
/// `OrganizationUnnamed` for no query or another; the abstract unit's refusal of the id.
pub fn organization(query: Option<&str>) -> Result<Uuid, Refusal> {
    match query.and_then(|text| text.strip_prefix(ORGANIZATION)).and_then(|rest| rest.strip_prefix('=')) {
        Some(named) => Ok(id::parse(named)?),
        None => Err(Refusal::OrganizationUnnamed),
    }
}
