//! The order of two decimals.

use super::exact::Decimal;
use super::scale::Scale;
use std::cmp::Ordering;

impl Decimal {
    /// How this decimal stands to another as a number, at any two scales: 1.50 equals 1.5. Exact, with no float, no widening
    /// and no multiplication: the finer decimal's units are cut at the coarser scale by a floor division, and what is left over
    /// settles a tie. This is the order of two values at two scales; two values of one declared scale are compared by their units.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Ordering {
        match self.scale.digits().cmp(&other.scale.digits()) {
            Ordering::Equal => self.units.cmp(&other.units),
            Ordering::Less => Self::coarse_against_fine(self.units, &self.scale, other),
            Ordering::Greater => Self::coarse_against_fine(other.units, &other.scale, self).reverse(),
        }
    }

    /// `coarse` units at `scale` against `fine`, a decimal of a finer scale. With P the ratio of the two scales (ten to the
    /// difference of their digits), fine units = q * P + r with 0 <= r < P. Then coarse * P is below fine units when coarse is
    /// below q, or equal to q with r above 0; equal when coarse is q with r = 0; above when coarse is above q. The fine units are
    /// cut by one floor division by ten for each digit the scales differ by, which gives q, and r is above 0 exactly when a
    /// digit cut is: the digits of a scale are read from `Scale::digits` alone.
    fn coarse_against_fine(coarse: i64, scale: &Scale, fine: &Self) -> Ordering {
        let mut quotient = fine.units;
        let mut tail = Ordering::Equal;
        for _digit in scale.digits()..fine.scale.digits() {
            tail = tail.min(0_i64.cmp(&quotient.rem_euclid(10)));
            quotient = quotient.div_euclid(10);
        }
        match coarse.cmp(&quotient) {
            Ordering::Equal => tail,
            ordered @ (Ordering::Less | Ordering::Greater) => ordered,
        }
    }
}
