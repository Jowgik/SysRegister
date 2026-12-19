//! The links as the trailer of a kind's body.

use crate::links::begins::Begins;
use crate::links::held::Links;
use crate::refusal::Refusal;
use base::codec::{Put, Take};
use base::fact::Need;

impl Links {
    /// The links as the trailer of a kind's body: nothing for a kind that declares none, else their count and each field with its
    /// target kind, its node kind and its need.
    pub(crate) fn put(&self, out: &mut Vec<u8>) {
        let Some(links) = self.declared() else {
            return;
        };
        out.count(links.len());
        for (field, link) in links {
            out.text(field);
            out.text(&link.target);
            out.text(&link.through);
            match &link.begins {
                Begins::In(state) => {
                    out.yes_no(true);
                    out.text(state);
                }
                Begins::Unnamed => out.yes_no(false),
            }
            out.number(link.need.number());
        }
    }

    /// The links read back from the end of a body: none when the body ends, else the trailer `put` wrote, each link through `with`,
    /// the door a declared link goes through.
    ///
    /// # Errors
    /// The codec's `BodyMalformed`, passed up whole in `Unit`, for a trailer that states no link: `put` writes none for a kind with
    /// no links, so those bytes are more than the body should hold, and the codec owns that case. `LinkRepeated`; `NeedUnknown` as
    /// the abstract unit's refusal of a need's number.
    pub(crate) fn get(input: &mut &[u8]) -> Result<Self, Refusal> {
        let mut links = Self::none();
        if input.ended() {
            return Ok(links);
        }
        let count = input.count()?;
        if count == 0 {
            // A trailer that states no link is bytes the body should not hold: the codec's BodyMalformed, passed up whole in
            // Unit, is the one refusal for it. The unit's own BodyMalformed is a count that disagrees with what follows.
            return Err(Refusal::from(base::refusal::Refusal::BodyMalformed));
        }
        for _each in 0..count {
            let (field, target, through) = (input.text()?, input.text()?, input.text()?);
            let state = if input.yes_no()? { Some(input.text()?) } else { None };
            let need = Need::from_number(input.number()?)?;
            links = match state {
                Some(named) => links.with_state(field, target, through, named, need)?,
                None => links.with(field, target, through, need)?,
            };
        }
        Ok(links)
    }
}
