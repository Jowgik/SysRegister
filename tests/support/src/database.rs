//! A database of its own for a test that hands its URL to another process (the front's binary, ADR 0005 section 8): created on the
//! server `DATABASE_URL` names and dropped, with the connections still open to it, when the value is dropped, so no test leaves
//! one behind.

use crate::shown;
use base::id;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;

/// A database created for one test, dropped with it.
#[derive(Debug)]
pub struct Database {
    url: String,
}

impl Database {
    /// A fresh database named `front_<name>_<id>`.
    ///
    /// # Errors
    /// `DATABASE_URL` unset or without a database name; the runtime or the database could not be made, shown.
    pub fn create(name: &str) -> Result<Self, String> {
        let named = std::env::var("DATABASE_URL").map_err(shown)?;
        let (server, _database) = named.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
        let url = format!("{server}/{}", format!("front_{name}_{}", id::issue()).replace('-', ""));
        crate::project::run(async { Postgres::create_database(&url).await.map_err(shown) })?;
        Ok(Self { url })
    }

    /// A fresh database of exactly this name, as a product's is named for its login (`engine::logins::Database::name`).
    ///
    /// # Errors
    /// As `create`.
    pub fn named(name: &str) -> Result<Self, String> {
        let base = std::env::var("DATABASE_URL").map_err(shown)?;
        let (server, _database) = base.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
        let url = format!("{server}/{name}");
        crate::project::run(async { Postgres::create_database(&url).await.map_err(shown) })?;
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
        let dropped = crate::project::run(async { Postgres::force_drop_database(&self.url).await.map_err(shown) });
        if let Err(why) = dropped {
            eprintln!("the database {} was not dropped: {why}", self.url);
        }
    }
}
