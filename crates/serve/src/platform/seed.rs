//! The opening of a seed the platform wall keeps sealed.

use super::wall::Platform;
use base::fact::FactType;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::secret;
use engine::keys::{KeyService, ValueId};
use record::fact::FactRow;
use zeroize::Zeroizing;

impl Platform {
    /// The seed the platform wall `wall` keeps as the sealed fact `sealed`, the operator's or a keeper's, opened by the key service.
    ///
    /// # Errors
    /// `PlatformSecretUnopened` when the key service does not open it; `PlatformSecretMalformed` when it is not the 32 bytes of a seed.
    pub(super) async fn opened_seed(keys: &dyn KeyService, wall: Uuid, sealed: &FactRow<Marked>) -> Result<Zeroizing<[u8; secret::BYTES]>, Refusal> {
        let blob = sealed.value().bytes_or(Refusal::PlatformSecretMalformed)?.to_vec();
        let plain = keys.open_value(wall, ValueId::fact(wall, sealed.tx(), sealed.unit(), sealed.attribute()), blob).await.map_err(Refusal::PlatformSecretUnopened)?;
        let value = plain.fact(&FactType::Bytes).map_err(Refusal::PlatformSecretUnopened)?;
        Ok(Zeroizing::new(<[u8; secret::BYTES]>::try_from(value.bytes_or(Refusal::PlatformSecretMalformed)?).map_err(|_not_a_seed| Refusal::PlatformSecretMalformed)?))
    }
}
