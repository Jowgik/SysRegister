//! One filter of a page.

use crate::keyed::page::value_test::Test;
use base::id::Uuid;

/// One filter of a page: a fact, by its attribute, and the test its current value must hold. A unit that holds no such fact
/// holds no test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub(super) attribute: Uuid,
    pub(super) test: Test,
}

impl Filter {
    /// The filter of `attribute` by `test`.
    #[must_use]
    pub const fn of(attribute: Uuid, test: Test) -> Self {
        Self { attribute, test }
    }
}
