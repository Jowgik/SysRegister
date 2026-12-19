//! The stating of a product's keys on the platform wall.

use crate::Front;
use crate::deploy::Target;
use base::id::Uuid;
use contract::attributes::PRODUCT;
use contract::refusal::Refusal;
use contract::state::{self, State};
use engine::command::{FactAsk, Starting};
use record::fact::Stance;

impl Front {
    /// Each of `keys`, an environment and the id of a key of it, stated as a key of `product`, in one act.
    ///
    /// # Errors
    /// The refusal of the act.
    pub(crate) async fn keys_stated(&self, product: Uuid, keys: &[(Target, Uuid)]) -> Result<(), Refusal> {
        let platform = &self.platform;
        let mut command = platform.command("states the keys made for a product's developer")?;
        for (target, key) in keys {
            command = command.starting(
                Starting::of_version(&platform.kinds.key)?
                    .stating(State::Active.stated()?)
                    .stating(FactAsk::new(PRODUCT, state::id(product)?, Stance::Assert))
                    .stating(FactAsk::new(target.key_attribute(), state::id(*key)?, Stance::Assert)),
            );
        }
        let opened = self.opened(platform.wall()).await?;
        let _stated = Refusal::applied(&opened.writer.apply(command).await?)?;
        Ok(())
    }
}
