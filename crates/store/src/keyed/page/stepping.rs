//! Lays out the steps that make a page.

use crate::keyed::key::Key;
use crate::keyed::page::after::After;
use crate::keyed::page::asked::Page;
use crate::keyed::page::cut::Cut;
use crate::keyed::page::direction::Direction;
use crate::keyed::page::inside::inside;
use crate::keyed::page::place::Place;
use crate::keyed::page::segment::Segment;
use crate::keyed::page::sort::Sort;
use crate::keyed::page::step::Step;
use crate::keyed::page::unkeyed::Unkeyed;
use crate::keyed::page::value_test::Test;

impl Page {
    /// Whether a unit that holds no value of the ordered fact can be on the page: it cannot when a filter tests that fact.
    fn may_lack(&self, sort: &Sort) -> bool {
        !self.filters.iter().any(|filter| filter.attribute == sort.attribute)
    }

    /// The steps that make the page, in the order they are run, from the cursor on.
    ///
    /// # Errors
    /// `Unkeyed::CursorWithoutOrder` for a cursor on a held value where the page has no order; `Unkeyed::CursorValueWrong` for a
    /// held value of another key than the ordered fact's.
    pub fn steps(&self) -> Result<Vec<Step>, Unkeyed> {
        match (&self.sort, &self.after) {
            (None, None) => Ok(vec![Step::Plain(None)]),
            (None, Some(After { place: Place::Lacking, unit })) => Ok(vec![Step::Plain(Some(*unit))]),
            (None, Some(After { place: Place::Held(_), unit: _ })) => Err(Unkeyed::CursorWithoutOrder),
            (Some(sort), None) => Ok(self.held_then_lacking(sort, self.segments(sort), None)),
            (Some(sort), Some(After { place: Place::Held(value), unit })) => {
                if value.key() != sort.key {
                    return Err(Unkeyed::CursorValueWrong);
                }
                let at = value.segment();
                let from: Vec<Segment> = self.segments(sort).into_iter().skip_while(|segment| *segment != at).collect();
                if from.first() != Some(&at) {
                    return Err(Unkeyed::CursorValueWrong);
                }
                Ok(self.held_then_lacking(sort, from, Some(Cut { value: value.clone(), unit: *unit })))
            }
            (Some(sort), Some(After { place: Place::Lacking, unit })) => Ok(if self.may_lack(sort) { vec![Step::Lacking(sort.clone(), Some(*unit))] } else { Vec::new() }),
        }
    }

    /// The segments of the ordered facts a page reads, in the order of the sort: the negatives and then the others for a whole
    /// number rising, the reverse falling; the one other segment for a yes or no and a text. A segment no test of the ordered fact
    /// names a number in is left out.
    fn segments(&self, sort: &Sort) -> Vec<Segment> {
        let all = match (&sort.key, &sort.direction) {
            (Key::Whole, Direction::Rising) => vec![Segment::Negative, Segment::Other],
            (Key::Whole, Direction::Falling) => vec![Segment::Other, Segment::Negative],
            (Key::Flag | Key::Words, Direction::Rising | Direction::Falling) => vec![Segment::Other],
        };
        all.into_iter()
            .filter(|segment| {
                self.filters.iter().filter(|filter| filter.attribute == sort.attribute).all(|filter| match &filter.test {
                    Test::Whole { low, high } => inside(*low, *high, segment.clone()).is_some(),
                    Test::Flag(_) | Test::Words(_) => true,
                })
            })
            .collect()
    }

    /// The held step of each segment, the first from the cursor if there is one, and then the lacking step when a unit with no value
    /// can be on the page.
    fn held_then_lacking(&self, sort: &Sort, segments: Vec<Segment>, cut: Option<Cut>) -> Vec<Step> {
        let mut cuts = std::iter::once(cut).chain(std::iter::repeat(None));
        let mut steps: Vec<Step> = segments.into_iter().zip(&mut cuts).map(|(segment, cut)| Step::Held(sort.clone(), segment, cut)).collect();
        if self.may_lack(sort) {
            steps.push(Step::Lacking(sort.clone(), None));
        }
        steps
    }
}
