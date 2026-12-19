//! The reopening of the platform wall a live database already holds.

use super::among::Among;
use super::attributes::OPERATOR_SECRET;
use super::kinds::Kinds;
use super::wall::Platform;
use crate::Opened;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::place::{KeyIds, Place};
use contract::refusal::Refusal;
use engine::keys::KeyService;
use engine::read::Read;
use engine::walls::{Holds, Walls};
use record::fact::FactRow;
use std::collections::BTreeMap;
use store::record::fact::FactColumn;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use trigger::key::{KeyEndRow, KeyRow, KeySet, OriginKey, PublicKey};

impl Platform {
    /// The platform wall the live database already holds, reopened, or none when it holds none: the wall among `held` (the live walls that
    /// opened) whose rows state the operator's sealed secret. The secret is opened by the key service; the operator's key, the
    /// origin, the agent and the portal's key id are read from the wall's own key rows, and the kinds are made from the wall as they
    /// were at its founding. The portal's key `portal` is the one the front is given now: begun on the wall when it holds no current
    /// key of those bytes, and every other key but the operator's ended, so a changed portal key replaces the old one.
    ///
    /// # Errors
    /// `PlatformUnreadable` when no wall states a secret but a live wall could not be opened, or when one issued before the earliest
    /// that states it could not be, so a platform may be among them: no other is founded; `PlatformSecretUnopened` and `PlatformSecretMalformed` for a secret the key
    /// service does not open or that is not a seed; `PlatformKeyMissing` when no key row holds the secret's public half; the engine's
    /// and the trigger unit's refusals of a read or an act.
    pub(crate) async fn stored(live: &Walls, keys: &dyn KeyService, portal: &[u8], held: &[Opened], unreadable: &[Uuid]) -> Result<Option<(Self, Opened)>, Refusal> {
        let mut walls = BTreeMap::new();
        for gone in unreadable {
            let _none = walls.insert(*gone, Holds::Unreadable);
        }
        for opened in held {
            let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Attribute, Cell::Id(OPERATOR_SECRET));
            let holds = match live.select(&opened.writer, &asked).await?.into_iter().next() {
                Some(row) => Holds::Stated((opened, row)),
                None => Holds::Silent,
            };
            let _none = walls.insert(opened.writer.wall(), holds);
        }
        match Among::of(walls) {
            Among::Platform(_wall, (opened, row)) => Ok(Some(Self::reopened(live, keys, portal, opened, &row).await?)),
            Among::Absent => Ok(None),
            Among::Unreadable => Err(Refusal::PlatformUnreadable),
        }
    }

    /// The platform wall of `opened`, whose operator's secret is the sealed fact `sealed` (`stored`).
    async fn reopened(live: &Walls, keys: &dyn KeyService, portal: &[u8], opened: &Opened, sealed: &FactRow<Marked>) -> Result<(Self, Opened), Refusal> {
        let wall = opened.writer.wall();
        let seed = Self::opened_seed(keys, wall, sealed).await?;
        let public = OriginKey::public_of(seed.as_slice())?;
        let rows: Vec<KeyRow<Marked>> = live.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?).await?;
        let ends: Vec<KeyEndRow<Marked>> = live.select(&opened.writer, &Read::<KeyEndRow<Marked>>::of()?).await?;
        let current = KeySet::of(wall, &rows, &ends)?;
        // The operator's row and the rows of the portal's key are read by their public bytes, by the store's own column.
        let operators: Vec<KeyRow<Marked>> = live.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Public, Cell::Bytes(public.to_vec()))).await?;
        let [operator] = operators.as_slice() else { return Err(Refusal::PlatformKeyMissing) };
        let operator = operator.public();
        let place = Place::new(wall, KeyIds::new(operator.origin(), operator.id(), operator.agent()), id::issue());
        let at = crate::now_micros()?;
        let standing = |key: &PublicKey| current.named(key.id()).is_ok_and(|held| held.valid_at(at).is_ok());
        let portals: Vec<KeyRow<Marked>> = live.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Public, Cell::Bytes(portal.to_vec()))).await?;
        let mut held = None;
        for row in &portals {
            if standing(row.public()) {
                held = Some(row.public());
            }
        }
        let platform = match held {
            Some(key) => Self { place, secret: seed, portal: key.id(), kinds: Kinds::of(wall)? },
            None => {
                let platform = Self { place, secret: seed, portal: id::issue(), kinds: Kinds::of(wall)? };
                let _registered = Refusal::applied(&opened.writer.apply(platform.command("registers the portal's key")?.beginning_key(platform.portal_key(portal)?)).await?)?;
                platform
            }
        };
        platform.latest_taken(live, opened).await?;
        platform.token_keys_taken(live, opened).await?;
        for key in rows.iter().map(KeyRow::public) {
            if key.id() != operator.id() && key.id() != platform.portal && standing(key) {
                let _ended = Refusal::applied(&opened.writer.apply(platform.command("ends a portal key that is no longer the portal's")?.ending_key(key.id())).await?)?;
            }
        }
        Ok((platform, opened.clone()))
    }
}
