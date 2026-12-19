//! The declaration of the platform wall's attributes.

use super::attributes::{KEEPER_SECRET, KEYHOLDER, OPERATOR_SECRET, PRODUCTION_KEY, SANDBOX_KEY, TOKEN_AGENT, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL};
use contract::attributes::{ACCOUNT, DEVELOPER, LIVE_WALL, MEMBERS, NAME, ORGANIZATION, PRODUCT, PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use contract::state::{self, STATE};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::FactRefusal;

/// The platform's declarations: its text attributes, the attributes whose facts are ids, declared as ids (`state::declared_id`), the
/// seeds, and the settings of a token key.
pub(super) fn declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    let texts = [STATE, ACCOUNT, NAME].iter().map(|attribute| state::declared(*attribute));
    let ids = [MEMBERS, ORGANIZATION, PROJECT_WALL, LIVE_WALL, PRODUCT, DEVELOPER, SANDBOX_WALL, SANDBOX_KEY, PRODUCTION_KEY, KEYHOLDER].iter().map(|attribute| state::declared_id(*attribute));
    let secrets = [OPERATOR_SECRET, KEEPER_SECRET].iter().map(|attribute| state::declared_secret(*attribute));
    texts.chain(ids).chain(secrets).chain(token_declarations()?.into_iter().map(Ok)).collect()
}

/// The declarations of the attributes a token key's unit states: a platform wall founded before token keys takes these with the kind
/// (`Platform::token_keys_taken`).
pub(super) fn token_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    let mut declared = Vec::new();
    for attribute in [TOKEN_WALL, TOKEN_PUBLISHABLE, TOKEN_AGENT, TOKEN_ORIGIN, TOKEN_KEY, TOKEN_MAKER] {
        declared.push(state::declared_id(attribute)?);
    }
    declared.push(state::declared_secret(TOKEN_SECRET)?);
    let longest = i64::try_from(base::blob::LIMIT).map_err(|_beyond_i64| Refusal::from(FactRefusal::LimitOutOfType))?;
    declared.push(FactDeclaration::of(TOKEN_SETTINGS, &StatedLimits::bytes(1, longest))?);
    Ok(declared)
}
