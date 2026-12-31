//! A product's own login to its databases (design.md E5 and E6; founder, 2026-12-03: "yes to both"). Products on one host share its
//! Postgres, each in databases of its own, so each product's front and sealer are given a login that owns those databases and enters no
//! other product's. The host's agent makes the login after the databases, hands each to it and closes each to every other login.
//!
//! The five fixed statements here are the engine's one exception to ban 13 (ADR 0002): sea-query builds none of them. Four are a
//! product's login; the fifth reads the database's own size through `pg_database_size` (founder, 2026-12-04: "ok. sounds good", to the
//! fifth fixed statement read through `pg_database_size`). Each is a case of `Statement`, its names are built from an id and a closed
//! type alone, so no outside text enters one, and `Prepared::login` is the one way to send one. The host's login sends the four of a
//! login, and a product's login sends one: it closes the database it makes for a replay. Any login sends the measure.
//!
//! A password is 32 random bytes, kept in the secrets database beside the sealer's seed and written once. The statement that makes the
//! login carries the password's verifier (RFC 5802, SCRAM-SHA-256), never the password, so the server's log holds none.

pub mod close;
pub mod closed;
pub mod create;
pub mod database;
pub mod enters;
pub mod hand;
pub mod made;
pub mod password;
pub mod reaching;
pub mod role;
mod sent;
pub mod typed;
pub mod unmake;
pub mod verifier;
mod verifier_text;
mod verifying;

pub use close::close;
pub use closed::Closed;
pub use create::create;
pub use database::Database;
pub use enters::enters;
pub use hand::hand;
pub use made::Made;
pub use password::{keep, kept};
pub use reaching::{open, own};
pub use role::role;
pub use typed::typed;
pub use unmake::unmake;
pub use verifier::Verifier;

use base::id::Uuid;

/// The engine's five fixed statements: four of a product's login, and the measure of the database's size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// The login made: it may connect and make a database, which the front's replay does (`serve::Replica`), and may make no login.
    Create {
        /// The product.
        product: Uuid,
        /// What the server keeps of its password.
        verifier: Verifier,
    },
    /// One of the product's databases given to its login.
    Own {
        /// The product.
        product: Uuid,
        /// The database.
        database: Database,
    },
    /// A database closed to every login that does not own it.
    Close {
        /// The database.
        closed: Closed,
    },
    /// The login dropped.
    Drop {
        /// The product.
        product: Uuid,
    },
    /// The bytes the database holds, as the server counts them: a read, and the one statement that changes nothing. The server
    /// names the connection's own database, so no name or value enters it from outside.
    Measure,
}

impl Statement {
    /// The statement's text, read by `Prepared::login` alone.
    pub(crate) fn text(&self) -> String {
        match self {
            Self::Create { product, verifier } => format!("CREATE ROLE \"{}\" LOGIN CREATEDB PASSWORD '{}'", role(*product), verifier.text()),
            Self::Own { product, database } => format!("ALTER DATABASE \"{}\" OWNER TO \"{}\"", database.name(*product), role(*product)),
            Self::Close { closed } => format!("REVOKE CONNECT, TEMPORARY ON DATABASE \"{}\" FROM PUBLIC", closed.name()),
            Self::Drop { product } => format!("DROP ROLE \"{}\"", role(*product)),
            Self::Measure => String::from("SELECT pg_database_size(current_database())"),
        }
    }
}
