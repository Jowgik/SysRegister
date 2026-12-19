// expect: E0451 private
// A kind property has private fields: its mod enters only by `Under::modded`, never set beside a name and a version by hand.
pub fn made(modded: record::start::Modded) -> record::start::Under {
    record::start::Under { pinned: loop {}, modding: record::start::Modding::Modded(modded) }
}
