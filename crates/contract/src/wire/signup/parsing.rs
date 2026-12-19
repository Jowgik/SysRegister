//! Reads the request that starts a developer.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::signup::Signup;
use crate::wire::signup::body::{CarriedBody, Start};
use crate::wire::signup::ids::Ids;
use base::id;

impl Start {
    /// The start of `POST /v1/platform/developer`.
    ///
    /// # Errors
    /// `BodyNotJson`; `CarriedIdsNotTwo` for a `carried` that names one id, none or the same id twice; the abstract unit's refusal of an id.
    pub fn parse(body: &[u8]) -> Result<Signup, Refusal> {
        let parsed: Self = json(body)?;
        let ids = match &parsed.carried {
            None => Ids::Issued,
            Some(CarriedBody { developer: Some(developer), organization: Some(organization) }) => {
                let (developer, organization) = (id::parse(developer)?, id::parse(organization)?);
                if developer == organization {
                    return Err(Refusal::CarriedIdsNotTwo);
                }
                Ids::Carried { developer, organization }
            }
            Some(CarriedBody { developer: Some(_), organization: None } | CarriedBody { developer: None, organization: Some(_) } | CarriedBody { developer: None, organization: None }) => return Err(Refusal::CarriedIdsNotTwo),
        };
        Ok(Signup { account: parsed.account, organization: parsed.organization, ids })
    }
}
