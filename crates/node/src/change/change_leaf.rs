//! The leaf of one membership change.

use super::membership::Change;
use super::numbered::Numbered;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::leaf::{Domain, Field};

const LEAF_TAG: &str = "membership";

impl<M> Change<M> {
    pub(super) fn leaf_of(wall: Uuid, transaction: Uuid, line: i64, numbered: Numbered) -> Result<[u8; 32], Refusal> {
        let Numbered { member, node, step, sequence, place, count_after } = numbered;
        let fields = [
            Field::Text(LEAF_TAG.into()),
            Field::Id(wall),
            Field::Id(transaction),
            Field::Int(line),
            Field::Id(node),
            Field::Int(member.atom().number()),
            Field::Id(member.id()),
            step.field(),
            Field::Int(sequence),
            Field::Int(place),
            Field::Int(count_after),
        ];
        Ok(Domain::Transaction.leaf(&fields)?)
    }
}
