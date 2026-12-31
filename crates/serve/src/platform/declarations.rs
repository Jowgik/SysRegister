//! The declaration of the platform wall's attributes.

use super::attributes::{ADMINISTERED_WALL, ADMINISTRATION_AGENT, ADMINISTRATION_SECRET, ISSUED_ENVIRONMENT, ISSUED_WALL, KEEPER_SECRET, KEYHOLDER, OPERATOR_SECRET, PRODUCTION_KEY, PRODUCT_PLAN, READINESS_CHECKS, READINESS_CLOSED, READINESS_MAKER, READINESS_OPENED, READINESS_VERSION, READINESS_WALL, SANDBOX_KEY, TOKEN_AGENT, TOKEN_ISSUER_KEY, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL, WEBHOOK_ENABLED_AFTER, WEBHOOK_MAKER, WEBHOOK_SIGNING_KEY, WEBHOOK_URL, WEBHOOK_WALL};
use contract::attributes::{ACCOUNT, DEVELOPER, LIVE_WALL, MEMBERS, NAME, ORGANIZATION, PRODUCT, PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use contract::state::{self, STATE};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::FactRefusal;

/// The platform's declarations: its text attributes, the attributes whose facts are ids, declared as ids (`state::declared_id`), the
/// seeds, and what each kind or version added after the first founding states.
pub(super) fn declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    let texts = [STATE, ACCOUNT, NAME].iter().map(|attribute| state::declared(*attribute));
    let ids = [MEMBERS, ORGANIZATION, PROJECT_WALL, LIVE_WALL, PRODUCT, DEVELOPER, SANDBOX_WALL, SANDBOX_KEY, PRODUCTION_KEY, KEYHOLDER].iter().map(|attribute| state::declared_id(*attribute));
    let secrets = [OPERATOR_SECRET, KEEPER_SECRET].iter().map(|attribute| state::declared_secret(*attribute));
    let kept = webhook_endpoint_declarations()?.into_iter().chain(readiness_declarations()?).chain(issue_declarations()?);
    let later = token_declarations()?.into_iter().chain(administration_declarations()?).chain(product_declarations()?).chain(kept);
    texts.chain(ids).chain(secrets).chain(later.map(Ok)).collect()
}

/// The declarations of the attributes a webhook endpoint's unit states (ADR 0023), taken as a platform administration agent's are.
pub(super) fn webhook_endpoint_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    Ok(vec![
        state::declared_id(WEBHOOK_WALL)?,
        state::declared(WEBHOOK_URL)?,
        state::declared_id(WEBHOOK_SIGNING_KEY)?,
        FactDeclaration::of(WEBHOOK_ENABLED_AFTER, &StatedLimits::number(0, i64::MAX))?,
        state::declared_id(WEBHOOK_MAKER)?,
    ])
}

/// The declarations of the attributes a readiness run's unit states (ADR 0023), taken as a platform administration agent's are.
pub(super) fn readiness_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    let longest = i64::try_from(base::blob::LIMIT).map_err(|_beyond_i64| Refusal::from(FactRefusal::LimitOutOfType))?;
    Ok(vec![
        state::declared_id(READINESS_WALL)?,
        FactDeclaration::of(READINESS_VERSION, &StatedLimits::number(1, i64::MAX))?,
        FactDeclaration::of(READINESS_OPENED, &StatedLimits::time(0, i64::MAX))?,
        FactDeclaration::of(READINESS_CLOSED, &StatedLimits::time(0, i64::MAX))?,
        FactDeclaration::of(READINESS_CHECKS, &StatedLimits::bytes(1, longest))?,
        state::declared_id(READINESS_MAKER)?,
    ])
}

/// The declarations of the attributes a wall's issue states (ADR 0023), taken as a platform administration agent's are.
pub(super) fn issue_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    Ok(vec![state::declared_id(ISSUED_WALL)?, state::declared(ISSUED_ENVIRONMENT)?])
}

/// The declarations of the attributes the Product kind's later versions add: a platform wall founded before one of them takes it with the
/// version that describes it (`Platform::latest_taken`).
pub(super) fn product_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    Ok(vec![state::declared(PRODUCT_PLAN)?])
}

/// The declarations of the attributes a platform administration agent's unit states: a platform wall founded before them takes these
/// with the kind (`Platform::kind_taken`).
pub(super) fn administration_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    Ok(vec![state::declared_id(ADMINISTERED_WALL)?, state::declared_id(ADMINISTRATION_AGENT)?, state::declared_secret(ADMINISTRATION_SECRET)?])
}

/// The declarations of the attributes a token key's unit states: a platform wall founded before one of them takes it with the kind's
/// version that describes it (`Platform::token_keys_taken`).
pub(super) fn token_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    let mut declared = Vec::new();
    for attribute in [TOKEN_WALL, TOKEN_PUBLISHABLE, TOKEN_AGENT, TOKEN_ORIGIN, TOKEN_KEY, TOKEN_MAKER] {
        declared.push(state::declared_id(attribute)?);
    }
    declared.push(state::declared_secret(TOKEN_SECRET)?);
    let longest = i64::try_from(base::blob::LIMIT).map_err(|_beyond_i64| Refusal::from(FactRefusal::LimitOutOfType))?;
    for attribute in [TOKEN_SETTINGS, TOKEN_ISSUER_KEY] {
        declared.push(FactDeclaration::of(attribute, &StatedLimits::bytes(1, longest))?);
    }
    Ok(declared)
}
