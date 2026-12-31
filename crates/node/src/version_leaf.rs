//! The leaf of one version of a node.

use crate::header::Header;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::leaf::{Domain, Field};

/// The text tag a leaf already written carries, under `Domain::Record`: the stopgap `Domain::Node` replaces
/// (docs/defects.md row 70). Read only by `leaf_of_record_tagged`, until the contract step removes it.
const LEAF_TAG: &str = "node";

/// The domain a version's leaf was made in: `Domain::Node` now, or `Domain::Record` under the text tag `node` for a
/// leaf already written, the stopgap `Domain::Node` replaces (docs/defects.md row 70).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeafTag {
    /// The node domain: every leaf written since `Domain::Node` went in.
    Node,
    /// The record domain under the text tag `node`: the form already-written leaves hold.
    RecordTag,
}

impl<M> Header<M> {
    /// The one formula of a version's leaf, in `Domain::Node`: the leaf before it, the node's identity (its wall and id),
    /// what it is realized under (its kind and the version of it), the version, the transaction, the time and each
    /// statement's fields (`fact::Statement`).
    pub(crate) fn leaf_of(&self, previous: Field<'static>, version: i64, tx: Uuid, time: i64, facts: &[[Field<'static>; 4]]) -> Result<[u8; 32], Refusal> {
        let fields = self.version_fields(previous, version, tx, time, facts, &LeafTag::Node)?;
        Ok(Domain::Node.leaf(&fields)?)
    }

    /// The leaf a version already written was made with: the same fields in `Domain::Record` under the text tag `node`,
    /// the stopgap `Domain::Node` replaces (docs/defects.md row 70). Read beside the node domain while those leaves
    /// migrate; the release's contract step removes it once no leaf in this form remains.
    pub(crate) fn leaf_of_record_tagged(&self, previous: Field<'static>, version: i64, tx: Uuid, time: i64, facts: &[[Field<'static>; 4]]) -> Result<[u8; 32], Refusal> {
        let fields = self.version_fields(previous, version, tx, time, facts, &LeafTag::RecordTag)?;
        Ok(Domain::Record.leaf(&fields)?)
    }

    /// The fields one version's leaf is made over, in the order of the one formula: the leaf before it, the node's
    /// identity, what it is realized under, the version, the transaction, the time, the count, then each statement's
    /// fields. A leaf of the record-tagged generation puts the text tag `node` after the previous leaf (row 70).
    fn version_fields<'a>(&'a self, previous: Field<'static>, version: i64, tx: Uuid, time: i64, facts: &[[Field<'static>; 4]], tag: &LeafTag) -> Result<Vec<Field<'a>>, Refusal> {
        let count = i64::try_from(facts.len()).map_err(|_beyond| Refusal::CountOverflow)?;
        let mut fields: Vec<Field<'a>> = vec![previous];
        match tag {
            LeafTag::Node => {}
            LeafTag::RecordTag => fields.push(Field::Text(LEAF_TAG.into())),
        }
        fields.extend([
            Field::Id(self.wall),
            Field::Id(self.id),
            Field::Text(self.under.name().into()),
            Field::Int(self.under.version()),
            Field::Int(version),
            Field::Id(tx),
            Field::Time(time),
            Field::Int(count),
        ]);
        for fact in facts {
            fields.extend(fact.iter().cloned());
        }
        Ok(fields)
    }
}
