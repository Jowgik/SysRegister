//! The census judged against a walk over the members (ADR 0020, decision 5): after every one of a run of joins, leaves and state moves of
//! units and nodes, each kept count equals the count made by reading each member, and the census equals the one made again from the
//! memberships and the states alone, as a restart makes it; a leave that would take a count below zero is refused and never held at
//! zero. No database. No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

#[cfg(test)]
mod tests {
    use crate::memory::census::Census;
    use crate::memory::placed::Placed;
    use base::id::{self, Uuid};
    use operators::refusal::Refusal;
    use operators::rule::{Filter, Headcount};
    use std::collections::{BTreeMap, BTreeSet};
    use support::failure::{Failure, same};

    /// What a unit or a node of kind `kind` is counted as at `turn`: each of three states in its turn, then a state the rows do not give.
    fn placed(kind: &str, turn: usize) -> Result<Placed, Failure> {
        let at = |state: &str| Placed::At { kind: kind.to_owned(), state: state.to_owned() };
        match turn.checked_rem(4) {
            Some(0) => Ok(at("requested")),
            Some(1) => Ok(at("confirmed")),
            Some(2) => Ok(at("cancelled")),
            Some(_fourth) => Ok(Placed::Unread),
            None => Err(Failure::overflow("the turn of a state")),
        }
    }

    /// `one` and `two` added.
    fn sum(one: usize, two: usize) -> Result<usize, Failure> {
        one.checked_add(two).ok_or_else(|| Failure::overflow("a turn of the walk"))
    }

    /// What a wall holds, read one membership at a time: what the census is compared with.
    struct Walked {
        stands: BTreeMap<Uuid, Placed>,
        held: BTreeSet<(Uuid, Uuid)>,
    }

    impl Walked {
        fn stands(&self, id: Uuid) -> Result<Placed, Failure> {
            self.stands.get(&id).cloned().ok_or_else(|| Failure::missing("unit or node of the walk", &id))
        }

        /// The count of `ids` made by reading each, and those whose state is not read.
        fn counted(&self, ids: impl Iterator<Item = Uuid>) -> Result<(Headcount, BTreeSet<Uuid>), Failure> {
            let (mut heads, mut unread) = (Headcount::none(), BTreeSet::new());
            for each in ids {
                match self.stands(each)? {
                    Placed::At { kind, state } => heads.join(&kind, &state)?,
                    Placed::Unread => {
                        let _new = unread.insert(each);
                    }
                }
            }
            Ok((heads, unread))
        }

        /// The census as a restart makes it: from the memberships and what each unit and node stands as.
        fn made_again(&self) -> Result<Census, Failure> {
            let mut census = Census::none();
            for (node, member) in &self.held {
                joined(&mut census, self, *node, *member)?;
            }
            Ok(census)
        }

        /// The kept counts of `census` equal the walk's, for every unit and node, and the census equals the one made again.
        fn agrees(&self, census: &Census) -> Result<(), Failure> {
            for each in self.stands.keys() {
                let members = self.counted(self.held.iter().filter(|(node, _member)| node == each).map(|(_node, member)| *member))?;
                let nodes = self.counted(self.held.iter().filter(|(_node, member)| member == each).map(|(node, _member)| *node))?;
                for (kept, walked) in [(census.members(*each), members), (census.nodes(*each), nodes)] {
                    let kept = match kept {
                        Some(tallied) => (tallied.heads().clone(), tallied.unread().clone()),
                        None => (Headcount::none(), BTreeSet::new()),
                    };
                    same("the kept count and the walk's", &kept, &walked)?;
                }
            }
            same("the census kept and the census made again", census, &self.made_again()?)
        }
    }

    /// `member` joins `node` in `census`, each placed as `walked` says when no count holds it yet: as the writer's memory does.
    fn joined(census: &mut Census, walked: &Walked, node: Uuid, member: Uuid) -> Result<(), Failure> {
        for each in [node, member] {
            if census.placed(each).is_none() {
                census.place(each, walked.stands(each)?);
            }
        }
        Ok(census.join(node, member)?)
    }

    /// `id` stands as `now` in `census` and in `walked`.
    fn moved(census: &mut Census, walked: &mut Walked, id: Uuid, now: Placed) -> Result<(), Failure> {
        let nodes: BTreeSet<Uuid> = walked.held.iter().filter(|(_node, member)| *member == id).map(|(node, _member)| *node).collect();
        let members: BTreeSet<Uuid> = walked.held.iter().filter(|(node, _member)| *node == id).map(|(_node, member)| *member).collect();
        census.stand(id, now.clone(), &nodes, &members)?;
        let _was = walked.stands.insert(id, now);
        Ok(())
    }

    #[test]
    fn deterministic_the_kept_counts_equal_a_walk_over_the_members_after_every_join_leave_and_state_move() -> Result<(), Failure> {
        let nodes = [id::issue(), id::issue(), id::issue()];
        let units = [id::issue(), id::issue(), id::issue(), id::issue(), id::issue()];
        let mut walked = Walked { stands: BTreeMap::new(), held: BTreeSet::new() };
        for node in nodes {
            let _new = walked.stands.insert(node, placed("class", 0)?);
        }
        for unit in units {
            let _new = walked.stands.insert(unit, placed("booking", 0)?);
        }
        let mut census = Census::none();
        // In each round two of every three pairs of a node and a unit change: the unit joins the node, or leaves it when it is in it.
        // Then every unit and every node moves one state on, so the rounds meet every state on both sides of a membership.
        for round in 0_usize..8_usize {
            for (at, node) in nodes.iter().enumerate() {
                for (beside, unit) in units.iter().enumerate() {
                    if sum(sum(round, at)?, beside)?.is_multiple_of(3) {
                        continue;
                    }
                    if walked.held.remove(&(*node, *unit)) {
                        census.leave(*node, *unit)?;
                    } else {
                        joined(&mut census, &walked, *node, *unit)?;
                        let _new = walked.held.insert((*node, *unit));
                    }
                    walked.agrees(&census)?;
                }
            }
            for (kind, ids) in [("booking", units.as_slice()), ("class", nodes.as_slice())] {
                for (place, each) in ids.iter().enumerate() {
                    moved(&mut census, &mut walked, *each, placed(kind, sum(sum(round, place)?, 1)?)?)?;
                    walked.agrees(&census)?;
                }
            }
        }
        // Every member leaves: nothing is held of any of them.
        for (node, member) in std::mem::take(&mut walked.held) {
            census.leave(node, member)?;
        }
        same("the census of no membership", &census, &Census::none())
    }

    #[test]
    fn correct_a_filter_over_requested_and_confirmed_counts_both() -> Result<(), Failure> {
        let mut heads = Headcount::none();
        for (kind, state) in [("booking", "requested"), ("booking", "confirmed"), ("booking", "confirmed"), ("booking", "cancelled"), ("waiting", "requested")] {
            heads.join(kind, state)?;
        }
        let either = Filter::all().in_states("requested", &["confirmed"])?;
        same("requested or confirmed, of any kind", &heads.taken(&either)?, &4)?;
        same("requested or confirmed bookings", &heads.taken(&either.of_kind("booking")?)?, &3)?;
        same("every member", &heads.taken(&Filter::all())?, &heads.total())
    }

    #[test]
    fn enforced_a_leave_that_would_take_a_count_below_zero_is_refused_and_not_held_at_zero() -> Result<(), Failure> {
        let (node, unit, other) = (id::issue(), id::issue(), id::issue());
        let mut census = Census::none();
        same("a leave of a node no count holds", &census.leave(node, unit), &Err(Refusal::CountOverflows))?;
        census.place(node, placed("class", 0)?);
        census.place(unit, placed("booking", 0)?);
        census.join(node, unit)?;
        same("a leave of a member not in the node", &census.leave(node, other), &Err(Refusal::CountOverflows))?;
        census.leave(node, unit)?;
        same("the leave asked again", &census.leave(node, unit), &Err(Refusal::CountOverflows))?;
        let mut heads = Headcount::none();
        heads.join("booking", "requested")?;
        let before = heads.clone();
        same("a leave in a state nobody stands in", &heads.leave("booking", "confirmed"), &Err(Refusal::CountOverflows))?;
        same("the count after the refused leave", &heads, &before)?;
        heads.leave("booking", "requested")?;
        same("the last one gone", &heads, &Headcount::none())?;
        same("one more", &heads.leave("booking", "requested"), &Err(Refusal::CountOverflows))
    }
}
