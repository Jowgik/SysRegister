//! The proof that every act a kind names fits one act.

use transaction::ceiling::Within;
use transaction::refusal::Refusal as CeilingRefusal;

/// 0 when the act `asked` describes fits the ceilings of one act, 1 when it does not: read only at compile time, by the proofs below.
const fn over(asked: Result<Within, CeilingRefusal>) -> usize {
    match asked {
        Ok(_fits) => 0,
        Err(_over) => 1,
    }
}

// Every act a kind names fits one act, proven when this crate compiles (`[(); 0]` against `[(); 1]`, as base's `coded!` table proves
// its codes), never checked at run time. A ceiling lowered below one of these acts fails the build here.
/// A start that states its state fact (entity, agent).
const _: [(); 0] = [(); over(Within::of(0, 1, 0, 1))];
/// A step that states the state fact again (entity, agent).
const _: [(); 0] = [(); over(Within::of(0, 1, 0, 0))];
/// One move of value by one path (entity).
const _: [(); 0] = [(); over(Within::of(1, 0, 0, 0))];
/// A node begun with one member, or one member joined (membership).
const _: [(); 0] = [(); over(Within::of(0, 0, 1, 1))];
