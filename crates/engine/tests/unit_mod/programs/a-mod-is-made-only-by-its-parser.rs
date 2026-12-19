// expect: E0451 private
// A unit's mod has private fields: it is made only by `Modded::of`, which admits its body as the bytes its encoding gives.
pub fn made() -> record::start::Modded {
    record::start::Modded { class: 2, body: b"open".to_vec() }
}
