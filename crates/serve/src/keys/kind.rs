//! The kinds of key the front makes, each with its text's prefix.

/// What every developer secret starts with (founder, 2026-12-14: the names must be SysRegister's).
pub const SECRET_PREFIX: &str = "sreg_secret_";

/// The prefix secrets were made under before 2026-12-14: read, never made.
pub const SECRET_PREFIX_BEFORE: &str = "jk_secret_";

/// What every publishable key starts with.
pub const PUBLISHABLE_PREFIX: &str = "sreg_pub_";

/// The prefix publishable keys were made under before 2026-12-14: read, never made.
pub const PUBLISHABLE_PREFIX_BEFORE: &str = "jk_publishable_";

/// The kinds of key the front makes, one closed set (founder, 2026-11-27: "we take supbase key model"): the developer's secret, held by
/// a backend, and the publishable key, held by a browser. Both are the same 80 bytes under their own prefix. Only a secret signs as the
/// developer: `Secret::parse` reads no other kind, and a publishable key is begun on no wall and placed nowhere until the founder rules
/// the grants it holds, so every act and read it signs is refused by the wall's own keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyKind {
    /// The developer's secret key, whose reads open sensitive values (the service role).
    Secret,
    /// The key a browser holds.
    Publishable,
}

impl KeyKind {
    /// What a key of this kind's text starts with: what the front makes from 2026-12-14.
    #[must_use]
    pub const fn prefix(&self) -> &'static str {
        match self {
            Self::Secret => SECRET_PREFIX,
            Self::Publishable => PUBLISHABLE_PREFIX,
        }
    }

    /// What a key of this kind's text started with before 2026-12-14: read for the keys already handed out, never made.
    #[must_use]
    pub const fn prefix_before(&self) -> &'static str {
        match self {
            Self::Secret => SECRET_PREFIX_BEFORE,
            Self::Publishable => PUBLISHABLE_PREFIX_BEFORE,
        }
    }
}
