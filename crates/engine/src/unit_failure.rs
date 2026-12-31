//! This crate's own refusals in its unit tests, each a refusal with its code (`support::row::Coded`), so a unit test passes one up with
//! `?` as `support::failure::Failure`. `support` states the same for the engine it links; a unit test's engine is another build of the
//! crate, whose types only this crate can name.

use crate::halt::Halt;
use support::row::Coded;

macro_rules! coded {
    ($($refusal:ty),+ $(,)?) => {
        $(impl Coded for $refusal {
            fn code(&self) -> &'static str {
                <$refusal>::code(self)
            }
        })+
    };
}

coded!(
    crate::cause::Cause,
    crate::declaration::refusal::FactRefusal,
    crate::declaration::refusal::Refusal,
    crate::kind_rules::refusal::Rule,
    crate::refusal::Refusal,
    crate::body::refusal::Refusal,
);

/// A halt's code is the one of the refusal it holds.
impl Coded for Halt {
    fn code(&self) -> &'static str {
        match self {
            Self::Rule(cause) => cause.code(),
            Self::Engine(refusal) => refusal.code(),
        }
    }
}
