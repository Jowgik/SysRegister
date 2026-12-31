//! The decision of a request's changes against the roster.

use super::held::Roster;
use super::nesting::Nesting;
use super::standing::Standing;
use super::tally::Tally;
use crate::change::{Draft, Numbered, Step};
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

impl Roster {
    /// Numbers the changes a request asks, in the order asked, whole or not at all: a join of a current member is
    /// `AlreadyMember`, a leave of one that is not is `NotMember`, a (node, member) named twice is `ChangeRepeated`. The
    /// roster itself is not changed (`absorb` does that once the act is written).
    ///
    /// # Errors
    /// `ChangeRepeated`; `AlreadyMember`; `NotMember`; `CountOverflow`.
    pub fn admit(&self, drafts: &[Draft]) -> Result<Vec<Numbered>, Refusal> {
        let mut seen: BTreeSet<(Uuid, Member)> = BTreeSet::new();
        let mut standing: BTreeMap<(Uuid, Member), Standing> = BTreeMap::new();
        let mut tally: BTreeMap<Uuid, Tally> = BTreeMap::new();
        let mut nesting = Nesting { joined: BTreeMap::new(), left: BTreeSet::new() };
        let mut numbered = Vec::with_capacity(drafts.len());
        for draft in drafts {
            let key = (draft.node(), draft.member());
            if !seen.insert(key.clone()) {
                return Err(Refusal::ChangeRepeated);
            }
            let held = self.stood(&standing, &key);
            match (draft.step(), held.follows(draft.step())) {
                (Step::Join | Step::Leave, true) => {}
                (Step::Join, false) => return Err(Refusal::AlreadyMember),
                (Step::Leave, false) => return Err(Refusal::NotMember),
            }
            self.nest(&mut nesting, draft)?;
            let sequence = held.clone().next()?;
            let (place, count) = self.counted(&tally, draft.node()).after(&draft.step())?;
            let _prior = standing.insert(key, Standing { sequence, step: draft.step() });
            let _prior = tally.insert(draft.node(), Tally { place, count });
            numbered.push(Numbered::checked(draft.member(), draft.node(), draft.step(), sequence, place, count, held)?);
        }
        Ok(numbered)
    }
}
