//! A database of its own for a test that hands its URL to another process (the front's binary, ADR 0005 section 8): created on the
//! server `DATABASE_URL` names and dropped, with the connections still open to it, when the value is dropped, so no test leaves
//! one behind.

use crate::failure::Failure;
use base::id;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::io::Write as _;
use std::sync::OnceLock;

/// The first failure of the error stream to take the line of a database not dropped. A drop returns nothing, so the next database
/// asked for is refused with it.
static UNTOLD: OnceLock<std::io::Error> = OnceLock::new();

/// Every line of a database not dropped was written.
fn told() -> Result<(), Failure> {
    match UNTOLD.get() {
        Some(failed) => Err(Failure::missing("line of a database not dropped on the error stream", failed)),
        None => Ok(()),
    }
}

/// A database created for one test, dropped with it.
#[derive(Debug)]
pub struct Database {
    url: String,
}

impl Database {
    /// A fresh database named `front_<name>_<id>`.
    ///
    /// # Errors
    /// `DATABASE_URL` unset or without a database name; the runtime or the database could not be made; the error stream did not take
    /// the line of an earlier database not dropped.
    pub fn create(name: &str) -> Result<Self, Failure> {
        told()?;
        let named = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
        let (server, _database) = named.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
        let url = format!("{server}/{}", format!("front_{name}_{}", id::issue()).replace('-', ""));
        crate::project::run(async { Ok(Postgres::create_database(&url).await?) })?;
        Ok(Self { url })
    }

    /// A fresh database of exactly this name, as a product's is named for its login (`engine::logins::Database::name`).
    ///
    /// # Errors
    /// As `create`.
    pub fn named(name: &str) -> Result<Self, Failure> {
        told()?;
        let base = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
        let (server, _database) = base.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
        let url = format!("{server}/{name}");
        crate::project::run(async { Ok(Postgres::create_database(&url).await?) })?;
        Ok(Self { url })
    }

    /// Its URL.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        let dropped = crate::project::run(async { Ok(Postgres::force_drop_database(&self.url).await?) });
        if let Err(why) = dropped
            && let Err(failed) = writeln!(std::io::stderr().lock(), "the database {} was not dropped: {why}", self.url)
        {
            let _first = UNTOLD.get_or_init(|| failed);
        }
    }
}
