//! The act a finding of the seal holds out.

use super::found::HeldBy;
use super::why::Why;
use base::id::Uuid;
use seal::verify::Finding;
use std::collections::HashMap;

/// The act of a finding of the seal, when the finding names one that holds units out: a row of a sealed commit that is not the
/// row the block sealed, or a transaction no block names. The wall root's paths are derived rows, rebuilt and not held out; a
/// block that does not hold together has no act.
pub(super) fn act_of(finding: &Finding<crate::refusal::Refusal>, commits: &HashMap<i64, Uuid>) -> Option<HeldBy> {
    let sealed = |commit: &i64| commits.get(commit).map(|tx| HeldBy { act: *tx, why: Why::SealFailed });
    match finding {
        Finding::<crate::refusal::Refusal>::RowChanged { commit, .. }
        | Finding::<crate::refusal::Refusal>::RowRemoved { commit, .. }
        | Finding::<crate::refusal::Refusal>::RowAdded { commit, .. }
        | Finding::<crate::refusal::Refusal>::RowRefused { commit, .. }
        | Finding::<crate::refusal::Refusal>::RowUnverifiable { commit, .. }
        | Finding::<crate::refusal::Refusal>::MembershipRunBroken { commit, .. } => sealed(commit),
        Finding::<crate::refusal::Refusal>::TransactionNotSealed { transaction } => Some(HeldBy { act: *transaction, why: Why::NotSealed }),
        // A repeat changes no unit, so a repeat no block names holds nobody out.
        Finding::<crate::refusal::Refusal>::RepeatNotSealed { .. }
        | Finding::<crate::refusal::Refusal>::RowOrphaned { .. }
        | Finding::<crate::refusal::Refusal>::RowKeyUnreadable { .. }
        | Finding::<crate::refusal::Refusal>::WallPathChanged { .. }
        | Finding::<crate::refusal::Refusal>::WallPathOrphaned { .. }
        | Finding::<crate::refusal::Refusal>::WallPathUnreadable { .. }
        | Finding::<crate::refusal::Refusal>::WallRootChanged { .. }
        | Finding::<crate::refusal::Refusal>::CommitNotSealed { .. }
        | Finding::<crate::refusal::Refusal>::BlockChanged { .. }
        | Finding::<crate::refusal::Refusal>::BlockRemoved { .. }
        | Finding::<crate::refusal::Refusal>::SequenceGap { .. }
        | Finding::<crate::refusal::Refusal>::TailRemoved { .. } => None,
    }
}
