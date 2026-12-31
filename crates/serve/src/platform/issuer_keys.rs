//! The issuers' public keys a token key's unit keeps on the platform wall.

use super::attributes::TOKEN_ISSUER_KEY;
use crate::Front;
use crate::app_users::Usher;
use crate::token::{KeptKey, SignedIn};
use base::fact::FactValue;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::command::{Changing, FactAsk};
use engine::read::Read;
use record::fact::{FactRow, Stance};
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Front {
    /// The issuer's key the sign-in `signed` held under, kept on the unit of `usher`'s token key: recorded by one act of the platform's
    /// operator when the unit keeps no such key, and by no act when it does. Two first sign-ins under one key record it once: the read and
    /// the act are one critical section. An issuer that gives new bytes under an id it used before is kept both, each by its own act.
    ///
    /// # Errors
    /// The refusals of `issuer_keys_kept`; the refusal of the act.
    pub(crate) async fn issuer_key_kept(&self, usher: &Usher, signed: &SignedIn) -> Result<(), Refusal> {
        let key = KeptKey::of(signed);
        if self.issuer_keys_kept(usher).await?.contains(&key) {
            return Ok(());
        }
        let _one = self.issuer_keys.lock().await;
        if self.issuer_keys_kept(usher).await?.contains(&key) {
            return Ok(());
        }
        let change = Changing::new(usher.unit()).stating(FactAsk::new(TOKEN_ISSUER_KEY, FactValue::bytes(&key.written()?)?, Stance::Assert));
        let opened = self.opened(self.platform.wall()).await?;
        let _kept = Refusal::applied(&opened.writer.apply(self.platform.command("keeps the public key of an issuer a token key's sign-in held under")?.changing(change)).await?)?;
        Ok(())
    }

    /// Every issuer's key the unit of `usher`'s token key ever stated: a key is a row of the one fact, and no later row takes it back.
    ///
    /// # Errors
    /// The refusals of the read; `IssuerKeysUnread` for a row that holds no key.
    pub(crate) async fn issuer_keys_kept(&self, usher: &Usher) -> Result<Vec<KeptKey>, Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(usher.unit())).equals(FactColumn::Attribute, Cell::Id(TOKEN_ISSUER_KEY));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        rows.iter().map(|row| KeptKey::read(row.value().bytes_or(Refusal::IssuerKeysUnread)?)).collect()
    }
}
