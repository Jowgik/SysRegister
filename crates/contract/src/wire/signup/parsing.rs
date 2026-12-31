//! Reads the request that starts a developer.

use crate::refusal::Refusal;
use crate::wire::signup::Signup;
use crate::wire::signup::body::{CarriedBody, Start};
use crate::wire::signup::ids::Ids;
use base::id;

impl Start {
    /// The start of `POST /v1/platform/developer`.
    ///
    /// # Errors
    /// `CarriedIdsNotTwo` for a `carried` that names one id, none or the same id twice; the abstract unit's refusal of an id.
    pub fn signup(self) -> Result<Signup, Refusal> {
        let ids = match &self.carried {
            None => Ids::Issued,
            Some(CarriedBody { developer: Some(developer), organization: Some(organization) }) => {
                let (developer, organization) = (id::parse(developer)?, id::parse(organization)?);
                if developer == organization {
                    return Err(Refusal::CarriedIdsNotTwo);
                }
                Ids::Carried { developer, organization }
            }
            Some(CarriedBody { developer: Some(_) | None, organization: None } | CarriedBody { developer: None, organization: Some(_) }) => return Err(Refusal::CarriedIdsNotTwo),
        };
        Ok(Signup { account: self.account, organization: self.organization, ids })
    }
}
