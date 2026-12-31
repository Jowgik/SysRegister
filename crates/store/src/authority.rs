//! The protected tables and the database roles that hold no write on them (design.md E6; founder, 2026-12-29:
//! "you can put protected app data and write authority under `SysRegister` ... nothing writes directly to db without sysregister
//! verifications"). One home decides the set: every table the store names in `crate::table`, the record's tables and the tables kept
//! beside them. One home names the four roles besides the engine login, each per product (`app`, `framework`, `old_client`, `direct`),
//! and selects the fixed statements that issue and verify their privileges; their text is written once in `crate::policy`, the store's
//! fixed-statement owner (ADR 0002; ban 13: sea-query builds no grant or revoke or role statement). The engine login owns the database
//! and its tables and keeps every write; the four roles are made with no login and hold a read alone on the environment databases'
//! protected tables, and nothing on the keys database. Every statement is a closed shape built from an id, a table name of
//! `protected()` and a word of `Role` or `Privilege`, so no outside text enters one.

use crate::table::{Kept, Table, Unsealed};
use base::id::Uuid;

/// The engine login of `product`, the owner role of its databases and tables: the one name every other role of the product is named
/// beside. `crates/engine/src/logins/role.rs` holds the same name for the login itself; `tests/authority.rs` holds them equal.
#[must_use]
pub fn owner(product: Uuid) -> String {
    format!("p{}", product.simple())
}

/// One role of a product besides the engine login: the roles whose clients never write a protected row directly.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// The application's role.
    App,
    /// The framework's role (official `LangGraph` and `OpenAI Agents` write support act through the engine's keys and roles).
    Framework,
    /// An older client's role.
    OldClient,
    /// A direct database client's role.
    Direct,
}

impl Role {
    /// Every role once, in one order, so every statement and check walks the same four.
    #[must_use]
    pub const fn each() -> [Self; 4] {
        [Self::App, Self::Framework, Self::OldClient, Self::Direct]
    }

    /// The role's one word, as its name ends and as a refusal names it.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Framework => "framework",
            Self::OldClient => "old_client",
            Self::Direct => "direct",
        }
    }

    /// The role's name on `product`'s server: the engine login's name, then the role's word.
    #[must_use]
    pub fn name(&self, product: Uuid) -> String {
        format!("{}_{}", owner(product), self.word())
    }
}

/// A table privilege the authority checks. The four writes are what no role but the engine login may hold; `Select` is the one read
/// grant the roles receive on the environment databases.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Privilege {
    /// Read a row.
    Select,
    /// Add a row.
    Insert,
    /// Change a row.
    Update,
    /// Remove a row.
    Delete,
    /// Remove every row of a table.
    Truncate,
}

impl Privilege {
    /// Every write privilege the roles may not hold, in one order.
    #[must_use]
    pub const fn writes() -> [Self; 4] {
        [Self::Insert, Self::Update, Self::Delete, Self::Truncate]
    }

    /// The privilege's word as Postgres takes it in its privilege check.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Select => "SELECT",
            Self::Insert => "INSERT",
            Self::Update => "UPDATE",
            Self::Delete => "DELETE",
            Self::Truncate => "TRUNCATE",
        }
    }
}

/// Every protected table once, in ascending order of its name: the record's tables, the unsealed tables beside them and the kept
/// tables, from the three enums of `crate::table`. A table added to any of them is protected without a second list.
#[must_use]
pub fn protected() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Table::each()
        .map(Table::name)
        .chain(Unsealed::each().map(|unsealed| unsealed.name()))
        .chain(Kept::each().map(|kept| kept.name()))
        .collect();
    names.sort_unstable();
    names
}

/// One fixed statement of the authority, its text written once in `crate::policy`. Every name in that text is built from `product`, a
/// table of `protected()` or a word of `Role` or `Privilege`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// One role of the product made, with no login and no server right beside its name.
    CreateRole {
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// One role of the product dropped.
    DropRole {
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// Every privilege on one protected table taken from one role.
    RevokeTable {
        /// The protected table.
        table: &'static str,
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// The read grant on one protected table given to one role.
    GrantRead {
        /// The protected table.
        table: &'static str,
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// The default privileges of the engine login's future tables in `public` taken from one role.
    RevokeDefault {
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// The read default privilege given to one role for the engine login's future tables in `public`.
    GrantReadDefault {
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// The relations in `public`: one text column, the table name.
    PublicTables,
    /// Whether one of the four roles is there: one boolean column.
    RoleExists {
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
    },
    /// Whether one of the four roles holds a privilege on a protected table.
    RoleHolds {
        /// The product.
        product: Uuid,
        /// The role.
        role: Role,
        /// The protected table.
        table: &'static str,
        /// The privilege asked.
        privilege: Privilege,
    },
    /// Whether the engine login holds a privilege on a protected table.
    OwnerHolds {
        /// The product.
        product: Uuid,
        /// The protected table.
        table: &'static str,
        /// The privilege asked.
        privilege: Privilege,
    },
    /// The owner of one protected table in `public`: one text column, the owner's role name.
    TableOwner {
        /// The protected table.
        table: &'static str,
    },
    /// The owner of the current database: one text column, the owner's role name.
    DatabaseOwner,
}

impl Statement {
    /// The statement's text, from the store's fixed-statement owner.
    #[must_use]
    pub fn text(&self) -> String {
        crate::policy::authority(self)
    }
}
