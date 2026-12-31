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
    use support::failure::{Failure, same};

    fn entity(state: Uuid, date: Uuid) -> Result<Entity, Refusal> {
        Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.with(date, Sensitivity::NotSensitive)
    }

    #[test]
    fn correct_a_business_date_is_marked_and_read_back() -> Result<(), Failure> {
        let (state, date) = (id::issue(), id::issue());
        let kind = entity(state, date)?.mark_business_date(date)?;
        let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("invoice", kind.clone())?;
        let body = version.encoded();
        let back = Version::<Entity>::stored(Class::Entity.number(), version.name(), version.version(), &body)?;
        let results = (kind.business_date(), back.body().business_date(), *back.body() == kind);
        same("the business date sealed and read back", &results, &(BusinessDate::Marked(date), BusinessDate::Marked(date), true))
    }

    #[test]
    fn correct_a_second_business_date_is_refused_jg1455() -> Result<(), Failure> {
        let (state, date, other) = (id::issue(), id::issue(), id::issue());
        let kind = entity(state, date)?.with(other, Sensitivity::NotSensitive)?.mark_business_date(date)?;
        same("a second business date", &kind.mark_business_date(other), &Err(Refusal::BusinessDateRepeated))?;
        same("the code of a second business date", Refusal::BusinessDateRepeated.code(), "JG1455")
    }

    #[test]
    fn correct_a_business_date_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), Failure> {
        let (state, date, outside) = (id::issue(), id::issue(), id::issue());
        same("an undescribed business date", &entity(state, date)?.mark_business_date(outside), &Err(Refusal::AttributeNotInKind))
    }

    #[test]
    fn correct_a_kind_marks_no_business_date_until_it_marks_one() -> Result<(), Failure> {
        let (state, date) = (id::issue(), id::issue());
        let results = (entity(state, date)?.business_date(), entity(state, date)?.mark_business_date(date)?.business_date());
        same("unmarked until marked", &results, &(BusinessDate::Unmarked, BusinessDate::Marked(date)))
    }
}
