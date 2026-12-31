//! The requests a second a key may make, as a front's settings state them for each environment (ADR 0005 section 6; founder, 2026-12-30:
//! "for self host, don't put any rate limit if devs don't put."; "no number. a dev can setup if needed. but we don't give.").

use contract::wire::Environment;
use std::num::NonZeroU32;

/// The requests a second each key of one environment may make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestLimit {
    /// The front's settings state no limit: no request is refused for the requests before it.
    Unlimited,
    /// The settings state this many, one or more.
    ASecond(NonZeroU32),
}

/// The limit of each environment, one for each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestLimits {
    sandbox: RequestLimit,
    live: RequestLimit,
}

impl RequestLimits {
    /// `sandbox` for the keys of sandbox walls, `live` for those of live walls.
    #[must_use]
    pub const fn new(sandbox: RequestLimit, live: RequestLimit) -> Self {
        Self { sandbox, live }
    }

    /// The limit of the keys of `environment`.
    #[must_use]
    pub const fn of(&self, environment: &Environment) -> &RequestLimit {
        match environment {
            Environment::Sandbox => &self.sandbox,
            Environment::Live => &self.live,
        }
    }
}
