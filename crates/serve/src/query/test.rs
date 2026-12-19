//! A condition as it is tested.

use super::scalar::Scalar;

/// A condition as it is tested: the operator with its typed values.
#[derive(Debug)]
pub enum Test {
    Eq(Scalar),
    Below(Scalar),
    AtMost(Scalar),
    Above(Scalar),
    AtLeast(Scalar),
    Between(Scalar, Scalar),
}
