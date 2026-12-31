//! The keys a key began on a wall.

use super::closing::Closing;
use super::seat::Seat;
use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cell;
use trigger::key::{KeyNamed, KeyRow};
use trigger::source::Source;

impl Front {
    /// Each key begun on the wall `opened`, by its id, with the key that signed the act that began it, read from the trigger of that act:
    /// who began a key is what the record says, never an id its holder chose. The wall's first key is begun by the founding act it signs.
    ///
    /// # Errors
    /// The refusals of reading the wall's rows.
    async fn beginners(&self, opened: &Opened) -> Result<BTreeMap<Uuid, Uuid>, Refusal> {
        let walls = self.walls(&opened.environment);
        let rows: Vec<KeyRow<Marked>> = walls.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?).await?;
        let asked = Read::<trigger::Row<'static, Marked>>::of()?.among(store::trigger::Column::Transaction, rows.iter().map(|row| Cell::Id(row.tx())).collect());
        let triggers: Vec<trigger::Row<'static, Marked>> = walls.select(&opened.writer, &asked).await?;
        let mut signed = BTreeMap::new();
        for trigger in &triggers {
            match trigger.source() {
                Source::Signed(proof) => {
                    let _one_a_transaction = signed.insert(trigger.transaction(), proof.key());
                }
                Source::Caused(_kind) => {}
            }
        }
        Ok(rows.iter().filter_map(|row| signed.get(&row.tx()).map(|signer| (row.public().id(), *signer))).collect())
    }

    /// The keys the keeper, whose seat is `seat`, began on the wall `opened`, its own left out: the keys the front made for the wall's
    /// developer. A key the developer began there is none of them.
    ///
    /// # Errors
    /// As `beginners`.
    pub(super) async fn begun_by(&self, opened: &Opened, seat: &Seat) -> Result<BTreeSet<Uuid>, Refusal> {
        let own = seat.ids.named(&KeyNamed::Id);
        Ok(self.beginners(opened).await?.into_iter().filter(|(key, signer)| *signer == own && *key != own).map(|(key, _signer)| key).collect())
    }

    /// Each key the keeper began on the walls of `seated` ended on the project wall, where it was begun too when it was made for a member
    /// (`found_sandbox`), and with it every key begun there by an act it signed, and by those keys in turn: a key on the project wall
    /// signs as its agent, so a way in the member made with their key is ended with it.
    ///
    /// # Errors
    /// The refusals of reading the walls and of each act.
    pub(crate) async fn begun_ended(&self, seated: &Closing) -> Result<(), Refusal> {
        let (keeper, seats) = match seated {
            Closing::Wallless => return Ok(()),
            Closing::Seated { keeper, seats } => (keeper, seats),
        };
        let project = self.opened(keeper.project()).await?;
        let began = self.beginners(&project).await?;
        let mut theirs = BTreeSet::new();
        for (opened, seat) in seats {
            theirs.extend(self.begun_by(opened, seat).await?.into_iter().filter(|key| began.contains_key(key)));
        }
        loop {
            let further: BTreeSet<Uuid> = began.iter().filter(|(key, signer)| theirs.contains(*signer) && !theirs.contains(*key)).map(|(key, _signer)| *key).collect();
            if further.is_empty() {
                break;
            }
            theirs.extend(further);
        }
        for key in theirs {
            self.ended(&project, keeper, key).await?;
        }
        Ok(())
    }
}
