//! Cuts a test's bounds to one segment.

use crate::keyed::page::segment::Segment;
use std::ops::Bound;

/// The whole numbers a test names inside one segment, each end included, none when the test names none there.
pub(super) fn inside(low: Bound<i64>, high: Bound<i64>, segment: Segment) -> Option<(i64, i64)> {
    let low = match low {
        Bound::Included(least) => least,
        Bound::Excluded(below) => below.checked_add(1)?,
        Bound::Unbounded => i64::MIN,
    };
    let high = match high {
        Bound::Included(most) => most,
        Bound::Excluded(above) => above.checked_sub(1)?,
        Bound::Unbounded => i64::MAX,
    };
    let (low, high) = match segment {
        Segment::Negative => (low, std::cmp::Ord::min(high, -1)),
        Segment::Other => (std::cmp::Ord::max(low, 0), high),
    };
    (low <= high).then_some((low, high))
}
