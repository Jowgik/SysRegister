// expect: compiles
// Beside unit-without-its-kind.rs: a unit is made by the version of the kind it is realized with, whatever the kind's class.
pub fn right(kind: &unit::shelf::Version<unit::membership::Membership>, start: record::start::Start<base::mark::Read>) -> unit::Unit<record::start::Start<base::mark::Read>> {
    kind.realize(start)
}
