// expect: E0451 of struct `unit::Unit` are private
// A unit is an atom realized with its kind's properties (founder, 2026-11-16: "unit is a realized atom with kinds properties"):
// `Unit` has no public field, so no unit is built outside its crate without the kind that realizes it (`Kind::realize`).
pub fn wrong(start: record::start::Start<base::mark::Read>, kind: unit::Pinned) -> unit::Unit<record::start::Start<base::mark::Read>> {
    unit::Unit { atom: start, kind }
}
