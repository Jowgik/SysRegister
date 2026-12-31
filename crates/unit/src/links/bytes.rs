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
    /// the door a declared link goes through. The bool says the extension trailer follows: a count of zero where the links would
    /// stand marks it when the kind declares no links, or follows the links when it declares some.
    ///
    /// # Errors
    /// The codec's refusal of a malformed body, passed up whole in `Unit`, for a trailer that states no link and no extension: `put`
    /// writes none for a kind with neither, so those bytes are more than the body should hold, and the codec owns that case.
    /// `LinkRepeated`; the abstract unit's refusal of a need's number, the source's own.
    pub(crate) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<(Self, bool), Refusal> {
        let mut links = Self::none();
        if input.ended() {
            return Ok((links, false));
        }
        let count = input.count()?;
        if count == 0 {
            return Ok((links, true));
        }
        for _each in 0..count {
            let (field, target, through) = (input.text()?, input.text()?, input.text()?);
            let state = if input.yes_no()? { Some(input.text()?) } else { None };
            let need = Need::taken::<T>(input.number()?)?;
            links = match state {
                Some(named) => links.with_state(field, target, through, named, need)?,
                None => links.with(field, target, through, need)?,
            };
        }
        if input.ended() {
            return Ok((links, false));
        }
        let extension = input.count()?;
        if extension != 0 {
            return Err(Refusal::from(T::malformed()));
        }
        Ok((links, true))
    }
}
