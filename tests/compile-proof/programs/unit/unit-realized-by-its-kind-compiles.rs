// expect: compiles
// Beside unit-without-its-kind.rs: a unit is made by the kind it is realized with, whatever its kind's fact kinds are.
pub fn right(kind: &unit::shelf::Version<unit::records::Entity>, start: record::start::Start<base::mark::Read>) -> unit::Unit<record::start::Start<base::mark::Read>> {
    kind.realize(start)
}
