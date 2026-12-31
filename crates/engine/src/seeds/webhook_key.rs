//! A product's webhook key as its wall holds it (ADR 0014; founder, 2026-12-22: "ok."): one unit of the webhook key kind for each key,
//! under the key's own id, its seed a sensitive fact the engine seals. The unit is started by one act of the wall, signed by the wall's
//! platform administration agent (`serve`), and its seed is read back by `Walls::webhook_seed` alone.

use base::id::Uuid;
use std::fmt;
use zeroize::Zeroizing;

/// The name of the webhook key kind, Jowgik's own, declared by a product's project wall and taken by each wall that holds a webhook key.
pub const WEBHOOK_KEY_KIND: &str = "JowgikWebhookKey";

/// The attribute a webhook key's unit states its seed by: 32 bytes, sensitive, stated once, by the act that starts the unit.
pub const WEBHOOK_KEY_SEED: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c40);

/// The seed of one webhook key, opened from its wall's sealed fact: made only by `Walls::webhook_seed`, so no seed of another source is one.
/// It is wiped when dropped, and `Debug` shows none of it.
///
/// ```compile_fail,E0451
/// fn wrong(key: base::id::Uuid, seed: zeroize::Zeroizing<[u8; 32]>) -> engine::seeds::WebhookSeed {
///     engine::seeds::WebhookSeed { key, seed }
/// }
/// ```
pub struct WebhookSeed {
    key: Uuid,
    seed: Zeroizing<[u8; 32]>,
}

impl WebhookSeed {
    /// The seed `seed` of the key `key`, where the sealed read opened it.
    pub(crate) const fn opened(key: Uuid, seed: Zeroizing<[u8; 32]>) -> Self {
        Self { key, seed }
    }

    /// The key's id: the id of its unit, and the one its endpoint names.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The seed's bytes.
    #[must_use]
    pub const fn seed(&self) -> &Zeroizing<[u8; 32]> {
        &self.seed
    }
}

impl fmt::Debug for WebhookSeed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("WebhookSeed").field("key", &self.key).field("seed", &"redacted").finish()
    }
}
