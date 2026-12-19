//! Finds the name a wall's fact goes by.

use base::id::Uuid;
use std::collections::BTreeMap;

/// The attributes the front itself states, as the numbers a match reads them by.
const STATE: u128 = crate::state::STATE.as_u128();
const ACCOUNT: u128 = crate::attributes::ACCOUNT.as_u128();
const NAME: u128 = crate::attributes::NAME.as_u128();
const MEMBERS: u128 = crate::attributes::MEMBERS.as_u128();
const ORGANIZATION: u128 = crate::attributes::ORGANIZATION.as_u128();
const PROJECT_WALL: u128 = crate::attributes::PROJECT_WALL.as_u128();
const LIVE_WALL: u128 = crate::attributes::LIVE_WALL.as_u128();
const PRODUCT: u128 = crate::attributes::PRODUCT.as_u128();
const DEVELOPER: u128 = crate::attributes::DEVELOPER.as_u128();
const SANDBOX_WALL: u128 = crate::attributes::SANDBOX_WALL.as_u128();

/// The name of an attribute the front itself states: the attribute every unit of a founded wall states its state by, and the platform
/// wall's own. Written once, so a read names them as it names a developer's.
const fn fixed(attribute: Uuid) -> Option<&'static str> {
    let bits = attribute.as_u128();
    if bits == STATE {
        Some("state")
    } else if bits == ACCOUNT {
        Some("account")
    } else if bits == NAME {
        Some("name")
    } else if bits == MEMBERS {
        Some("members")
    } else if bits == ORGANIZATION {
        Some("organization")
    } else if bits == PROJECT_WALL {
        Some("project_wall")
    } else if bits == LIVE_WALL {
        Some("live_wall")
    } else if bits == PRODUCT {
        Some("product")
    } else if bits == DEVELOPER {
        Some("developer")
    } else if bits == SANDBOX_WALL {
        Some("sandbox_wall")
    } else {
        None
    }
}

/// The name a wall's fact of `attribute` goes by: the front's fixed one, or the one its declaring act stated beside its declaration
/// (`stated`, as `Front::labels` reads them). A fact whose declaration was made without a name has none, which a read says as none,
/// never a guess.
#[must_use]
pub fn name_of(stated: &BTreeMap<Uuid, String>, attribute: Uuid) -> Option<&str> {
    match fixed(attribute) {
        Some(name) => Some(name),
        None => stated.get(&attribute).map(String::as_str),
    }
}
