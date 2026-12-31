//! The end of every key of a closing product.

use super::closing::Closing;
use super::stands::stands;
use crate::Front;
use crate::wall_keys::WallKeys;
use contract::refusal::Refusal;
use trigger::key::KeyNamed;

impl Front {
    /// Every key that stands on each wall of `closing` ended by the keeper, the keeper's own key last and alone (ADR 0011; founder,
    /// 2026-12-15: "ended."). Each act ends every other key that stands when the wall's rows are read; the rows are read again after it, so
    /// a key begun while the act was made is ended by the next, and the keeper's own key is ended only once no other key stands, after
    /// which no key on the wall can sign. A wall whose keeper's key has ended was finished by an earlier call and is left as it is.
    ///
    /// # Errors
    /// The refusals of reading each wall's keys and of each act.
    pub(crate) async fn keys_closed(&self, closing: &Closing) -> Result<(), Refusal> {
        let (keeper, seats) = match closing {
            Closing::Wallless => return Ok(()),
            Closing::Seated { keeper, seats } => (keeper, seats),
        };
        for (opened, seat) in seats {
            let own = seat.ids.named(&KeyNamed::Id);
            // The platform administration agent's key does not end: it is the key a restore begins the keeper's new key with
            // (ADR 0017:31; founder, 2026-12-21: "then C").
            let administration = match self.administrator_of(opened.writer.wall()).await? {
                Some(administrator) => self.administrator_seat(opened, &administrator).await?.map(|seat| seat.ids.named(&KeyNamed::Id)),
                None => None,
            };
            loop {
                let WallKeys { held, begun } = self.wall_key_ids(opened).await?;
                if !stands(held.named(own)?) {
                    break;
                }
                let mut others = Vec::new();
                for key in begun {
                    if key != own && Some(key) != administration && stands(held.named(key)?) {
                        others.push(key);
                    }
                }
                if others.is_empty() {
                    let _own = Refusal::applied(&opened.writer.apply(keeper.ends(seat,"ends the keeper's own key: the product is closed", &[own])?).await?)?;
                    break;
                }
                let _ended = Refusal::applied(&opened.writer.apply(keeper.ends(seat,"ends the product's keys: the product is closing", &others)?).await?)?;
            }
        }
        Ok(())
    }
}
