//! One statement of a page.

use crate::keyed::page::cut::Cut;
use crate::keyed::page::segment::Segment;
use crate::keyed::page::sort::Sort;
use base::id::Uuid;

/// One statement of a page, in the order the steps are run: each is run with the rows the page still wants, and the next only
/// when the rows so far fall short.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The units that hold the ordered fact, after the cursor if one stands on a held value.
    Held(Sort, Segment, Option<Cut>),
    /// The units that hold no such fact, after this unit if the cursor stands there.
    Lacking(Sort, Option<Uuid>),
    /// Every unit, after this unit if a cursor stands there, for a page with no order.
    Plain(Option<Uuid>),
}
