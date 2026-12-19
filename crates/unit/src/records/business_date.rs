//! The fact a kind marks as its business date.

use base::id::Uuid;

/// The fact a kind marks as its business date, or the absence of one (founder-rulings.md, 2026-11-29, "C1"): at most one per
/// kind, and the as-of read takes it, never an attribute a caller names. A case, never an option, so a read over a kind that
/// marks none is refused rather than read by a fact the caller guessed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusinessDate {
    /// The kind marks no business date.
    Unmarked,
    /// The fact of this attribute is the kind's business date.
    Marked(Uuid),
}

#[cfg(test)]
mod tests {
    use crate::records::{BusinessDate, Entity, Sensitivity, Stateful};
    use crate::access::Access;
    use crate::refusal::Refusal;
    use crate::shelf::{Class, Shelf, Version};
    use base::id;
    use base::id::Uuid;

    fn shown<E: std::fmt::Debug>(error: E) -> String {
        format!("{error:?}")
    }

    fn entity(state: Uuid, date: Uuid) -> Result<Entity, String> {
        let kind = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
        kind.with(date, Sensitivity::NotSensitive).map_err(shown)
    }

    #[test]
    fn correct_a_business_date_is_marked_and_read_back() -> Result<(), String> {
        let (state, date) = (id::issue(), id::issue());
        let kind = entity(state, date)?.mark_business_date(date).map_err(shown)?;
        let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("invoice", kind.clone()).map_err(shown)?;
        let body = version.encoded();
        let back = Version::<Entity>::stored(Class::Entity.number(), version.name(), version.version(), &body).map_err(shown)?;
        let results = (kind.business_date(), back.body().business_date(), *back.body() == kind);
        if results == (BusinessDate::Marked(date), BusinessDate::Marked(date), true) {
            Ok(())
        } else {
            Err(format!("the business date sealed and read back: got {results:?}"))
        }
    }

    #[test]
    fn correct_a_second_business_date_is_refused_jg1455() -> Result<(), String> {
        let (state, date, other) = (id::issue(), id::issue(), id::issue());
        let kind = entity(state, date)?.with(other, Sensitivity::NotSensitive).map_err(shown)?.mark_business_date(date).map_err(shown)?;
        let refused = kind.mark_business_date(other);
        if refused == Err(Refusal::BusinessDateRepeated) && Refusal::BusinessDateRepeated.code() == "JG1455" {
            Ok(())
        } else {
            Err(format!("a second business date want BusinessDateRepeated JG1455, got {refused:?}"))
        }
    }

    #[test]
    fn correct_a_business_date_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), String> {
        let (state, date, outside) = (id::issue(), id::issue(), id::issue());
        let refused = entity(state, date)?.mark_business_date(outside);
        if refused == Err(Refusal::AttributeNotInKind) {
            Ok(())
        } else {
            Err(format!("an undescribed business date want AttributeNotInKind, got {refused:?}"))
        }
    }

    #[test]
    fn correct_a_kind_marks_no_business_date_until_it_marks_one() -> Result<(), String> {
        let (state, date) = (id::issue(), id::issue());
        let results = (entity(state, date)?.business_date(), entity(state, date)?.mark_business_date(date).map_err(shown)?.business_date());
        if results == (BusinessDate::Unmarked, BusinessDate::Marked(date)) {
            Ok(())
        } else {
            Err(format!("unmarked until marked: got {results:?}"))
        }
    }
}
