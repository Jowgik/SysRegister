// expect: E0616 field `ending` of struct
// The declaration an end names is read through the end's own `Ended::ends` (audit O10), the key the ends are held by: the end's
// fields are its own, so no caller selects the ends of a declaration by reading their parts.
pub fn wrong(end: &engine::declaration::measure::MeasureEndRow<base::mark::Read>) -> engine::declaration::end::Ending {
    end.ending
}
