// expect: E0624 associated function `of` is private
// A command's content held under the ceilings of one act is made only by the engine's count of it (crates/engine/src/plan.rs,
// `Bounded::of`, Decided 2026-11-15d, 1), and a plan is built only from it: no caller outside the engine holds an act as
// under its ceilings.
pub fn wrong(content: &engine::command::Content) -> engine::plan::Bounded<'_> {
    engine::plan::Bounded::of(content)
}
