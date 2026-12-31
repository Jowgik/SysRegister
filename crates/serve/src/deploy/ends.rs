//! What the kinds of a wall and the kinds of a file ask of the ends of the wall's kinds.

use crate::kinds::KindEndAnswer;
use contract::definitions::{Compiled, Declared};
use contract::founding::AGENT;
use engine::kind_rules::kinds::WallKinds;
use engine::seeds::WEBHOOK_KEY_KIND;
use std::collections::BTreeSet;

/// Whether a caller of the deploy route signs the steps of a kind's end: a caller written before the steps were is asked none, and is told
/// the kinds its file leaves out (bar 12, expand first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signs {
    /// It does.
    Ends,
    /// It says it does not, or says nothing.
    NoEnds,
}

impl Signs {
    /// What the body's `ends_kinds` says.
    pub(super) const fn of(said: Option<bool>) -> Self {
        match said {
            Some(true) => Self::Ends,
            Some(false) | None => Self::NoEnds,
        }
    }
}

/// The ends of a wall's kinds beside a file.
#[derive(Debug)]
pub struct Ends {
    /// The kinds the wall holds that the file no longer holds and no act gave an end, in order: a deploy deprecates each.
    pub(super) left_out: Vec<String>,
    /// The kinds the file holds that an act gave an end, in order: a deploy puts each back.
    pub(super) back: Vec<String>,
    /// Every kind of the wall an act gave an end.
    pub(super) ending: Vec<KindEndAnswer>,
}

/// Whether the kind named `name` is one the platform puts on every wall, never a file's to leave out: the Agent kind its founding declares and
/// the kind of its webhook keys.
fn placed_by_platform(name: &str) -> bool {
    name == AGENT || name == WEBHOOK_KEY_KIND
}

impl Ends {
    /// The ends of `held`, the kinds a wall holds, beside `compiled`, the file's, as a reader sees them at `now`. Nothing is decided by
    /// `now`: it says which of the ends have come, and the engine judges each step at the time its act records.
    pub(super) fn of(held: &WallKinds, compiled: &Compiled, now: i64) -> Self {
        let filed: BTreeSet<&str> = compiled.kinds().iter().map(Declared::name).collect();
        let mut ends = Self { left_out: Vec::new(), back: Vec::new(), ending: Vec::new() };
        for name in held.usable_names() {
            match KindEndAnswer::of(name, &held.life(name, now)) {
                Some(end) => {
                    if filed.contains(name) {
                        ends.back.push(name.to_owned());
                    }
                    ends.ending.push(end);
                }
                None => {
                    if !filed.contains(name) && !placed_by_platform(name) {
                        ends.left_out.push(name.to_owned());
                    }
                }
            }
        }
        ends
    }
}
