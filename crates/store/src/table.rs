//! Table (founder-rulings.md#hash-and-seal, "1. per table"): every table the schema creates, a closed set the compiler
//! holds, and the one home of each table's name (founder-rulings.md#no-sql-and-strict-code: "everything must be typed
//! sealed and hased"). Every `Iden` of the store and the engine reads its table's name here, and the seal reads this enum as
//! its own (`seal::table::Table`): a block holds one root per table its commit wrote leaves in, in the order of this enum (the
//! order of the names), so the order a commit names its tables in changes nothing. A table no commit writes leaves in (the
//! attempts, the wall root's nodes) has no root in any block. The name is written into a leaf and a head, and the record never
//! reads it back: where a table is stored, its variant is where it is written. A wall's exported history names a block's tables by
//! this name, and `from_name` reads it back there.

use base::refusal::Refusal;
use sea_query::Iden;

/// Each table once, with its number and its names. The number is given once and never moved or reused: a table stated by its
/// number is read back by `from_number`, one match, never by a search over the names, and one stated by its name by `from_name`,
/// whose comparisons are made from this list; each refuses what names no table. The names are its name in the store,
/// and on the seal's blocks table its count column, its root column and the two checks of that pair. The enum names each table at module level, where a program outside the crate can name
/// it; each method of a table here is a match with no catch-all arm, so a table of the enum with no names here is a build error.
macro_rules! tables {
    ($($(#[doc = $doc:literal])+ $table:ident = $number:literal => $name:literal),+ $(,)?) => {
        /// A table of the record, in ascending order of its name, made here from the one list of `tables!`, one arm a
        /// table, with its doc, its number and its names; every method is a match over it with no catch-all arm.
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Table {
            $(
                $(#[doc = $doc])+
                $table,
            )+
        }

        base::numbered!(Table, number, Refusal::TableUnknown, $($table = $number),+);

        impl Table {
            /// Every table once, in ascending order of its name: read from the one list of this macro (ban 19).
            pub fn each() -> impl Iterator<Item = Self> {
                [$(Self::$table),+].into_iter()
            }

            /// The table's name in the store.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$table => $name),+
                }
            }

            /// The table a stated name names: the inverse of `name`, one comparison a table, made from the same list.
            ///
            /// # Errors
            /// `TableUnknown` when no table has the name.
            pub fn from_name(name: &str) -> Result<Self, Refusal> {
                $(
                    if name == $name {
                        return Ok(Self::$table);
                    }
                )+
                Err(Refusal::TableUnknown)
            }

            /// The table's count column on the seal's blocks table.
            #[must_use]
            pub const fn count_column(&self) -> &'static str {
                match self {
                    $(Self::$table => concat!($name, "_count")),+
                }
            }

            /// The table's root column on the seal's blocks table.
            #[must_use]
            pub const fn root_column(&self) -> &'static str {
                match self {
                    $(Self::$table => concat!($name, "_root")),+
                }
            }

            /// The blocks table's check that the table's count and root are both present or both absent.
            #[must_use]
            pub const fn whole_check(&self) -> &'static str {
                match self {
                    $(Self::$table => concat!("seal_blocks_", $name, "_whole")),+
                }
            }

            /// The blocks table's check that the table's count is one or more where present.
            #[must_use]
            pub const fn positive_check(&self) -> &'static str {
                match self {
                    $(Self::$table => concat!("seal_blocks_", $name, "_count_positive")),+
                }
            }
        }
    };
}

// BEGIN GENERATED TABLES
tables! {
    #[doc = "The act nodes table: what each act's node records of the act (the operation it called, the level it entered by)."]
    ActNodes = 1 => "act_nodes",
    #[doc = "The action facts table: the facts each action states."]
    ActionFacts = 2 => "action_facts",
    #[doc = "The actions table: one action for each act."]
    Actions = 3 => "actions",
    #[doc = "The attempts table: how many attempts each refusal refused since the row before."]
    Attempts = 24 => "attempts",
    #[doc = "The commands table: each command, stored whole with the act it made."]
    Commands = 4 => "commands",
    #[doc = "The fact declaration ends table: the declarations a transaction ended."]
    FactDeclarationEnds = 5 => "fact_declaration_ends",
    #[doc = "The fact declarations table: the facts a transaction declared."]
    FactDeclarations = 6 => "fact_declarations",
    #[doc = "The facts table: the facts of each unit."]
    Facts = 25 => "facts",
    #[doc = "The grant nodes table: the operation each grant node grants."]
    GrantNodes = 7 => "grant_nodes",
    #[doc = "The holdings table: one unit's net in one measure in one transaction, with the balance after it."]
    Holdings = 26 => "holdings",
    #[doc = "The measure ends table: the measure declarations a transaction ended."]
    MeasureEnds = 8 => "measure_ends",
    #[doc = "The measures table: the measures a transaction declared."]
    Measures = 9 => "measures",
    #[doc = "The memberships table: the membership changes of the transactions, with the columns that name each member by the table of its atom."]
    Memberships = 10 => "memberships",
    #[doc = "The node current table: the last version of each node."]
    NodeCurrent = 11 => "node_current",
    #[doc = "The node facts table: the facts each node version states."]
    NodeFacts = 12 => "node_facts",
    #[doc = "The node versions table: each version of a node."]
    NodeVersions = 13 => "node_versions",
    #[doc = "The nodes table: the node each act begins, with its facts."]
    Nodes = 14 => "nodes",
    #[doc = "The origin key ends table: the keys an act ended."]
    OriginKeyEnds = 15 => "origin_key_ends",
    #[doc = "The origin keys table: the public keys an act began."]
    OriginKeys = 16 => "origin_keys",
    #[doc = "The paths table: the amounts each transaction moves from one unit to another."]
    Paths = 27 => "paths",
    #[doc = "The repeats table: each refusal that repeats the agent's last one, one row with its command whole (Decided 2026-11-14b, A and B)."]
    Repeats = 17 => "repeats",
    #[doc = "The transaction facts table: the facts each transaction states."]
    TransactionFacts = 18 => "transaction_facts",
    #[doc = "The transactions table."]
    Transactions = 19 => "transactions",
    #[doc = "The trigger facts table: the facts each trigger states."]
    TriggerFacts = 20 => "trigger_facts",
    #[doc = "The triggers table."]
    Triggers = 21 => "triggers",
    #[doc = "The unit versions table."]
    UnitVersions = 22 => "unit_versions",
    #[doc = "The units table: the unit each start makes."]
    Units = 23 => "units",
    #[doc = "The wall root nodes table: the nodes of the wall root's tree each batch changed."]
    WallRootNodes = 28 => "wall_root_nodes",
}
// END GENERATED TABLES

/// A table the seal keeps no root of and no commit writes leaves in: the wall's keys, their destruction, the personal values' keys, the sealers' seeds, the products'
/// logins, the seal's own blocks, the list of the walls a record founded and the walls' request log. Its names are here, beside `Table`'s, so each table's name has one home; it is no `Table`, so no count or root
/// column on the blocks table is implied for it. The refusal units are sealed all the same, in a log of their own whose blocks are the
/// refusal seals, so the wall's blocks count nothing of them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unsealed {
    /// The sealer seeds table: each product's sealer's seed, in the secrets database.
    SealerSeeds,
    /// The product logins table: the password of each product's own login, in the secrets database.
    ProductLogins,
    /// The webhook seeds table: the seed of each webhook key of a product, one row for each key, in the secrets database (ADR 0014; ADR
    /// 0005: one key per endpoint).
    WebhookSeeds,
    /// The product plans table: each product's plan, in the secrets database.
    ProductPlans,
    /// The wall keys table: each wall's key, held by the key service.
    WallKeys,
    /// The destroyed wall keys table: each wall whose key was destroyed.
    WallKeysDestroyed,
    /// The personal value keys table: each personal value's data key, wrapped under its wall's wrapping key, held by the key service.
    PersonalValueKeys,
    /// The seal's blocks table.
    SealBlocks,
    /// The founded walls table: the id of each wall the record founded.
    FoundedWalls,
    /// The request log: each request a proof proved, one line under the wall that proof proved (defects row 142).
    RequestLog,
    /// The refusal units table: each unit and node a refused move names, with what it breaks.
    RefusalUnits,
    /// The refusal seals table: the blocks of each wall's log of its refusal units, one for each refusal that names units.
    RefusalSeals,
}

impl Unsealed {
    /// Every table once, so a root that covers every table the store names reads them from here and no hand-kept list.
    pub fn each() -> impl Iterator<Item = Self> {
        [
            Self::SealerSeeds,
            Self::ProductLogins,
            Self::WebhookSeeds,
            Self::ProductPlans,
            Self::WallKeys,
            Self::WallKeysDestroyed,
            Self::PersonalValueKeys,
            Self::SealBlocks,
            Self::FoundedWalls,
            Self::RequestLog,
            Self::RefusalUnits,
            Self::RefusalSeals,
        ]
        .into_iter()
    }

    /// The table's name in the store.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::SealerSeeds => "sealer_seeds",
            Self::ProductLogins => "product_logins",
            Self::WebhookSeeds => "webhook_seeds",
            Self::ProductPlans => "product_plans",
            Self::WallKeys => "wall_keys",
            Self::WallKeysDestroyed => "wall_keys_destroyed",
            Self::PersonalValueKeys => "personal_value_keys",
            Self::SealBlocks => "seal_blocks",
            Self::FoundedWalls => "founded_walls",
            Self::RequestLog => "request_log",
            Self::RefusalUnits => "refusal_units",
            Self::RefusalSeals => "refusal_seals",
        }
    }
}

/// A table of a record kind kept in a table of its own (`crate::kept`), appended to and read back, made by its own create and never by a
/// step of the schema. Its names are here, beside `Table`'s and `Unsealed`'s, so each table's name has one home.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kept {
    /// The product backups table: what each product's backups came to, in the secrets database.
    ProductBackups,
    /// The backup keys table: the keys each product's backups are sealed under, in a database of their own.
    BackupKeys,
    /// The product stands table: where each product's databases stand, in the secrets database.
    ProductStands,
    /// The product stops table: each product's stop state, in the secrets database.
    ProductStops,
    /// The product allocations table: the system user, the ports and the server size each product holds on its host, in the secrets
    /// database.
    ProductAllocations,
    /// The webhook waiting table: the webhook attempts still to come, in the environment's database.
    WebhookWaiting,
    /// The webhook endpoints table: the endpoints registered, in the environment's database.
    WebhookEndpoints,
    /// The webhook deliveries table: what each delivery came to, in the environment's database.
    WebhookDeliveries,
    /// The webhook enables table: each enable of an endpoint, in the environment's database.
    WebhookEnables,
    /// The readiness runs table: each readiness run, in the sandbox environment's database.
    ReadinessRuns,
    /// The usage rows table: each usage event, in the environment's database.
    UsageRows,
    /// The plane ledger table: the lines of the plane's ledger, in the plane's database.
    PlaneLedger,
    /// The plane addresses table: each product's label and gate address, in the plane's database.
    PlaneAddresses,
    /// The plane allocations table: what the plane gave each product on its host, in the plane's database.
    PlaneAllocations,
    /// The effect events table: each append-only effect state step of a wall, in the environment's database.
    EffectEvents,
    /// The outbox events table: each append-only outbox state step of a wall, in the environment's database.
    OutboxEvents,
}

impl Kept {
    /// Every table once, so a root that covers every table the store names reads them from here and no hand-kept list.
    pub fn each() -> impl Iterator<Item = Self> {
        [
            Self::ProductBackups,
            Self::BackupKeys,
            Self::ProductStands,
            Self::ProductStops,
            Self::ProductAllocations,
            Self::WebhookWaiting,
            Self::WebhookEndpoints,
            Self::WebhookDeliveries,
            Self::WebhookEnables,
            Self::ReadinessRuns,
            Self::UsageRows,
            Self::PlaneLedger,
            Self::PlaneAddresses,
            Self::PlaneAllocations,
            Self::EffectEvents,
            Self::OutboxEvents,
        ]
        .into_iter()
    }

    /// The table's name in the store.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::ProductBackups => "product_backups",
            Self::BackupKeys => "backup_keys",
            Self::ProductStands => "product_stands",
            Self::ProductStops => "product_stops",
            Self::ProductAllocations => "product_allocations",
            Self::WebhookWaiting => "webhook_waiting",
            Self::WebhookEndpoints => "webhook_endpoints",
            Self::WebhookDeliveries => "webhook_deliveries",
            Self::WebhookEnables => "webhook_enables",
            Self::ReadinessRuns => "readiness_runs",
            Self::UsageRows => "usage_rows",
            Self::PlaneLedger => "plane_ledger",
            Self::PlaneAddresses => "plane_addresses",
            Self::PlaneAllocations => "plane_allocations",
            Self::EffectEvents => "effect_events",
            Self::OutboxEvents => "outbox_events",
        }
    }
}

impl Iden for Kept {
    fn unquoted(&self) -> &str {
        self.name()
    }
}
