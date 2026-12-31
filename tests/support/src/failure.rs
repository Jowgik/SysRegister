//! Why a test failed: the one sealed type every test returns (founder, 2026-12-23: "why would I keep loose-type? are you not getting
//! my point?"). Each variant names what failed and holds it: the value wanted beside the one got, a refusal with its code, or the error
//! of the system, a database or a parser as that library gave it, never its text. An error kept whole is read back through
//! `std::error::Error::source`. Each failure holds the line that made it, so a test names no place by hand.
//!
//! A test returns `Result<(), Failure>` and passes an error up with `?`: every refusal with a code (`row::Coded`) and every library error
//! named here converts. There is no variant for any other error: one that converts to nothing does not compile, and takes a variant here.
//! Nothing converts a failure into a text, so a test that returns a text cannot take one up.

use crate::row::Coded;
use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::panic::Location;
use std::path::{Path, PathBuf};

/// A value as its `Debug` shows it, kept because the value itself is of the test's own type.
#[derive(Clone, PartialEq, Eq)]
pub struct Seen {
    form: Box<str>,
}

impl Seen {
    /// `value` as its `Debug` shows it.
    #[must_use]
    pub fn of<T: Debug + ?Sized>(value: &T) -> Self {
        Self { form: format!("{value:?}").into_boxed_str() }
    }
}

impl Debug for Seen {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        out.write_str(&self.form)
    }
}

/// Why a test failed.
pub enum Failure {
    /// A value is not the one wanted.
    Unequal { at: &'static Location<'static>, what: &'static str, want: Seen, got: Seen },
    /// A refusal was wanted, and something else was got.
    Unrefused { at: &'static Location<'static>, code: &'static str, want: Seen, got: Seen },
    /// A refusal came where none was wanted.
    Refused { at: &'static Location<'static>, code: &'static str, refusal: Seen },
    /// `what` is not in the value that must hold it.
    Missing { at: &'static Location<'static>, what: &'static str, within: Seen },
    /// Values stand where none may: each of them.
    Standing { at: &'static Location<'static>, what: &'static str, found: Vec<Seen> },
    /// A step of a check failed: the step, and why.
    Within { step: Seen, cause: Box<Failure> },
    /// A number does not fit its type.
    Overflow { at: &'static Location<'static>, what: &'static str },
    /// A path is not under the root it is shown from.
    Outside { at: &'static Location<'static>, path: PathBuf, root: PathBuf },
    /// A lock's holder ended before it gave the lock back.
    Poisoned { at: &'static Location<'static> },
    /// A variable of the environment is unset or is not text.
    Variable { at: &'static Location<'static>, name: &'static str, source: std::env::VarError },
    /// The system refused a file or a directory.
    File { at: &'static Location<'static>, path: PathBuf, source: std::io::Error },
    /// The system refused an input or output of no named file.
    Io { at: &'static Location<'static>, source: std::io::Error },
    /// The database library failed.
    Database { at: &'static Location<'static>, source: sqlx::Error },
    /// The database library's migrator failed.
    Migration { at: &'static Location<'static>, source: sqlx::migrate::MigrateError },
    /// A task of the runtime ended before its value.
    Task { at: &'static Location<'static>, source: tokio::task::JoinError },
    /// A text is no JSON, or not the JSON of its type.
    Json { at: &'static Location<'static>, source: serde_json::Error },
    /// A text is no whole number.
    Number { at: &'static Location<'static>, source: std::num::ParseIntError },
    /// A number is outside the type it is read into.
    Range { at: &'static Location<'static>, source: std::num::TryFromIntError },
    /// Bytes are not UTF-8.
    Utf8 { at: &'static Location<'static>, source: std::str::Utf8Error },
    /// Bytes are not as many as their type holds.
    Length { at: &'static Location<'static>, source: std::array::TryFromSliceError },
    /// A time is before the one it is measured from.
    Clock { at: &'static Location<'static>, source: std::time::SystemTimeError },
    /// A statement was given values that are not one a column.
    Statement { at: &'static Location<'static>, source: sea_query::error::Error },
    /// A text is no refusal's code. The error is no `std::error::Error`, so it is read from this variant and not from `source`.
    MalformedCode { at: &'static Location<'static>, source: base::CodeMalformed },
    /// A Rust source file does not parse.
    Unparsed { at: &'static Location<'static>, file: PathBuf, source: syn::Error },
}

impl Failure {
    /// `got` is not `want`.
    #[track_caller]
    #[must_use]
    pub fn unequal<W: Debug + ?Sized, G: Debug + ?Sized>(what: &'static str, want: &W, got: &G) -> Self {
        Self::Unequal { at: Location::caller(), what, want: Seen::of(want), got: Seen::of(got) }
    }

    /// `want` is not the refusal `got` gave.
    #[track_caller]
    #[must_use]
    pub fn unrefused<R: Coded, G: Debug + ?Sized>(want: &R, got: &G) -> Self {
        Self::Unrefused { at: Location::caller(), code: want.code(), want: Seen::of(want), got: Seen::of(got) }
    }

    /// `what` is not in `within`.
    #[track_caller]
    #[must_use]
    pub fn missing<T: Debug + ?Sized>(what: &'static str, within: &T) -> Self {
        Self::Missing { at: Location::caller(), what, within: Seen::of(within) }
    }

    /// `found`, each value of `what`, stands where none may.
    #[track_caller]
    #[must_use]
    pub fn standing<T: Debug>(what: &'static str, found: &[T]) -> Self {
        Self::Standing { at: Location::caller(), what, found: found.iter().map(Seen::of).collect() }
    }

    /// `what` does not fit its type: what a `checked_` call that gives none becomes.
    #[track_caller]
    #[must_use]
    pub const fn overflow(what: &'static str) -> Self {
        Self::Overflow { at: Location::caller(), what }
    }

    /// The variable `name` could not be read.
    #[track_caller]
    #[must_use]
    pub const fn variable(name: &'static str, source: std::env::VarError) -> Self {
        Self::Variable { at: Location::caller(), name, source }
    }

    /// The system refused `path`.
    #[track_caller]
    #[must_use]
    pub fn file(path: &Path, source: std::io::Error) -> Self {
        Self::File { at: Location::caller(), path: path.to_owned(), source }
    }

    /// The Rust source `file` does not parse.
    #[track_caller]
    #[must_use]
    pub fn unparsed(file: &Path, source: syn::Error) -> Self {
        Self::Unparsed { at: Location::caller(), file: file.to_owned(), source }
    }

    /// `path` is not under `root`.
    #[track_caller]
    #[must_use]
    pub fn outside(path: &Path, root: &Path) -> Self {
        Self::Outside { at: Location::caller(), path: path.to_owned(), root: root.to_owned() }
    }

    /// This failure, as the one of the step `step`.
    #[must_use]
    pub fn within<T: Debug + ?Sized>(self, step: &T) -> Self {
        Self::Within { step: Seen::of(step), cause: Box::new(self) }
    }
}

/// `got` must be `want`.
///
/// # Errors
/// `Unequal`, with both.
#[track_caller]
pub fn same<T: Debug + PartialEq + ?Sized>(what: &'static str, got: &T, want: &T) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, want, got)) }
}

/// `found` must be empty.
///
/// # Errors
/// `Standing`, with every value found.
#[track_caller]
pub fn none<T: Debug>(what: &'static str, found: &[T]) -> Result<(), Failure> {
    if found.is_empty() { Ok(()) } else { Err(Failure::Standing { at: Location::caller(), what, found: found.iter().map(Seen::of).collect() }) }
}

impl Display for Failure {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unequal { at, what, want, got } => write!(out, "{at}: {what}: want {want:?}, got {got:?}"),
            Self::Unrefused { at, code, want, got } => write!(out, "{at}: want the refusal {want:?} ({code}), got {got:?}"),
            Self::Refused { at, code, refusal } => write!(out, "{at}: refused {refusal:?} ({code})"),
            Self::Missing { at, what, within } => write!(out, "{at}: no {what} in {within:?}"),
            Self::Standing { at, what, found } => {
                write!(out, "{at}: {what}: {} found", found.len())?;
                for each in found {
                    write!(out, "\n{each:?}")?;
                }
                Ok(())
            }
            Self::Within { step, cause } => write!(out, "{step:?}: {cause}"),
            Self::Overflow { at, what } => write!(out, "{at}: {what} does not fit its type"),
            Self::Outside { at, path, root } => write!(out, "{at}: {} is not under {}", path.display(), root.display()),
            Self::Poisoned { at } => write!(out, "{at}: the holder of a lock ended before it gave the lock back"),
            Self::Variable { at, name, source } => write!(out, "{at}: the variable {name}: {source}"),
            Self::File { at, path, source } => write!(out, "{at}: {}: {source}", path.display()),
            Self::Io { at, source } => write!(out, "{at}: {source}"),
            Self::Database { at, source } => write!(out, "{at}: {source:?}"),
            Self::Migration { at, source } => write!(out, "{at}: {source:?}"),
            Self::Task { at, source } => write!(out, "{at}: {source}"),
            Self::Json { at, source } => write!(out, "{at}: {source}"),
            Self::Number { at, source } => write!(out, "{at}: {source}"),
            Self::Range { at, source } => write!(out, "{at}: {source}"),
            Self::Utf8 { at, source } => write!(out, "{at}: {source}"),
            Self::Length { at, source } => write!(out, "{at}: {source}"),
            Self::Clock { at, source } => write!(out, "{at}: {source}"),
            Self::Statement { at, source } => write!(out, "{at}: {source}"),
            Self::MalformedCode { at, source } => write!(out, "{at}: {source:?}"),
            Self::Unparsed { at, file, source } => write!(out, "{at}: {}:{}: {source}", file.display(), source.span().start().line),
        }
    }
}

/// The failure as the test harness prints it: the same lines as `Display`, so a report of many values reads one a line.
impl Debug for Failure {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, out)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Variable { source, .. } => Some(source),
            Self::File { source, .. } | Self::Io { source, .. } => Some(source),
            Self::Database { source, .. } => Some(source),
            Self::Migration { source, .. } => Some(source),
            Self::Task { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            Self::Number { source, .. } => Some(source),
            Self::Range { source, .. } => Some(source),
            Self::Utf8 { source, .. } => Some(source),
            Self::Length { source, .. } => Some(source),
            Self::Clock { source, .. } => Some(source),
            Self::Statement { source, .. } => Some(source),
            Self::Unparsed { source, .. } => Some(source),
            Self::Within { cause, .. } => Some(cause.as_ref()),
            Self::MalformedCode { .. }
            | Self::Unequal { .. }
            | Self::Unrefused { .. }
            | Self::Refused { .. }
            | Self::Missing { .. }
            | Self::Standing { .. }
            | Self::Overflow { .. }
            | Self::Outside { .. }
            | Self::Poisoned { .. } => None,
        }
    }
}

impl<R: Coded> From<R> for Failure {
    #[track_caller]
    fn from(refusal: R) -> Self {
        Self::Refused { at: Location::caller(), code: refusal.code(), refusal: Seen::of(&refusal) }
    }
}

/// The front's refusal has a code and no equality, so it is no `Coded`.
impl From<contract::refusal::Refusal> for Failure {
    #[track_caller]
    fn from(refusal: contract::refusal::Refusal) -> Self {
        Self::Refused { at: Location::caller(), code: refusal.code(), refusal: Seen::of(&refusal) }
    }
}

/// The store's refusal of a tag has no code of its own: it is the engine's refusal it becomes, which has one.
impl From<store::tag::TagRefusal> for Failure {
    #[track_caller]
    fn from(refusal: store::tag::TagRefusal) -> Self {
        Self::from(engine::refusal::Refusal::from(refusal))
    }
}

impl<T> From<std::sync::PoisonError<T>> for Failure {
    #[track_caller]
    fn from(_held: std::sync::PoisonError<T>) -> Self {
        Self::Poisoned { at: Location::caller() }
    }
}

/// Each library error with the variant that keeps it whole.
macro_rules! kept {
    ($($error:ty => $variant:ident),+ $(,)?) => {
        $(impl From<$error> for Failure {
            #[track_caller]
            fn from(source: $error) -> Self {
                Self::$variant { at: Location::caller(), source }
            }
        })+
    };
}

kept!(
    std::io::Error => Io,
    sqlx::Error => Database,
    sqlx::migrate::MigrateError => Migration,
    tokio::task::JoinError => Task,
    serde_json::Error => Json,
    std::num::ParseIntError => Number,
    std::num::TryFromIntError => Range,
    std::str::Utf8Error => Utf8,
    std::array::TryFromSliceError => Length,
    std::time::SystemTimeError => Clock,
    sea_query::error::Error => Statement,
    base::CodeMalformed => MalformedCode,
);
