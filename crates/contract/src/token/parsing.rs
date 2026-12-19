//! Reads an app user's sign-in from its body.

use crate::refusal::Refusal;
use crate::token::body::SignInBody;
use crate::token::sign_in::SignIn;
use crate::wire;
use base::id;

impl SignIn {
    /// The sign-in a body holds.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of the id; `NotBase64`; `DeviceKeyMalformed` for a key that is not 32 bytes.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: SignInBody = wire::json(body)?;
        let public = <[u8; 32]>::try_from(wire::bytes(&parsed.public)?).map_err(|_not_thirty_two| Refusal::DeviceKeyMalformed)?;
        Ok(Self { publishable: id::parse(&parsed.publishable)?, token: parsed.token, public })
    }
}
