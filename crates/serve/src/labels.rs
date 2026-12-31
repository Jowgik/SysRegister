//! The names of the facts of a wall, read from its stored commands (ADR 0005 section 5; founder, 2026-11-27): each declaring act that
//! stated a name beside its declaration (`engine::declaration::name::stated`), whether the act was a made command or a signed JSON
//! body. The names' one derivation stands in `contract::names`; reading them from a wall's rows is the server's, because it reads
//! through the wall's writer. A declaration that stated no name has none, never a guess.

use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use engine::recorded::row::CommandRow;
use std::collections::BTreeMap;

impl Front {
    /// The names of the facts of the wall `opened`, read from its stored commands: each declaring act that stated a name beside its
    /// declaration (`engine::declaration::name::stated`). Every command is read by the engine's own parser under the kinds the wall
    /// holds, the one reader of a stored body; a name the body states is read from that parsed command, never by a second JSON reader.
    ///
    /// # Errors
    /// The engine's refusal of a row, of a command's bytes or of a stored body.
    pub(crate) async fn labels(&self, opened: &Opened) -> Result<BTreeMap<Uuid, String>, Refusal> {
        let kinds = opened.writer.kinds().await?;
        let rows: Vec<CommandRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &Read::<CommandRow<Marked>>::of()?).await?;
        let mut stated = BTreeMap::new();
        for row in &rows {
            let command = row.sent()?.parsed(&kinds)?;
            stated.extend(engine::declaration::name::stated(&command).into_iter().map(|(attribute, name)| (attribute, String::from(name))));
        }
        Ok(stated)
    }
}
