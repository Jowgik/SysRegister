//! The restating of a token key's settings on the platform wall, and every settings it was ever kept with.

use super::attributes::{TOKEN_MAKER, TOKEN_SETTINGS};
use crate::Front;
use crate::app_users::{Terms, Usher};
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::state;
use engine::cause::Cause;
use engine::command::{Changing, FactAsk};
use engine::read::Read;
use record::fact::{FactRow, Stance};
use store::record::fact::FactColumn;
use store::stored::Cell;
use transaction::refusal::Refusal as TransactionRefusal;

impl Front {
    /// The settings of `usher` stated anew on its token key's unit, in one act of the platform's operator, with `maker`, the agent of its
    /// wall whose signed request asked for them. No other fact of the unit is in the act, so the publishable id, the agent, the origin, the
    /// key and the seed stay as they were stated. The platform wall's one writer orders two changes at once, and each is a version of the
    /// unit. The settings the unit holds already, asked by the agent it names already, are what the ask wants: the writer finds that the
    /// act changes nothing and makes no version, and the ask is answered as the one before it.
    ///
    /// # Errors
    /// Every other refusal of the act.
    pub(crate) async fn usher_restated(&self, usher: &Usher, maker: Uuid) -> Result<(), Refusal> {
        let change = Changing::new(usher.unit())
            .stating(FactAsk::new(TOKEN_SETTINGS, FactValue::bytes(&usher.terms().written()?)?, Stance::Assert))
            .stating(FactAsk::new(TOKEN_MAKER, state::id(maker)?, Stance::Assert));
        let opened = self.opened(self.platform.wall()).await?;
        match Refusal::applied(&opened.writer.apply(self.platform.command("changes the settings of a token key, which keeps its own key")?.changing(change)).await?) {
            Ok(_changed) => Ok(()),
            Err(Refusal::Refused(Cause::Transaction(TransactionRefusal::ChangesNothing))) => Ok(()),
            Err(refused) => Err(refused),
        }
    }

    /// The terms of every settings the unit of `usher`'s token key ever stated, the ones in force among them: settings are a row of the one
    /// fact, and no later row takes it back.
    ///
    /// # Errors
    /// The refusals of the read; `PlatformSecretMalformed` for a row that holds no settings; as `Terms::read`.
    pub(crate) async fn terms_kept(&self, usher: &Usher) -> Result<Vec<Terms>, Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(usher.unit())).equals(FactColumn::Attribute, Cell::Id(TOKEN_SETTINGS));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        rows.iter().map(|row| Terms::read(row.value().bytes_or(Refusal::PlatformSecretMalformed)?, usher.terms().key().publishable())).collect()
    }
}
