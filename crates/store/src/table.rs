//! Table (founder-rulings.md#hash-and-seal, "1. per table"): every table the schema creates, a closed set the compiler
//! holds, and the one home of each table's name (founder-rulings.md#no-sql-and-strict-code: "everything must be typed
//! sealed and hased"). Every `Iden` of the store and the engine reads its table's name here, and the seal reads this enum as
//! its own (`seal::table::Table`): a block holds one root per table its commit wrote leaves in, in the order of this enum (the
//! order of the names), so the order a commit names its tables in changes nothing. A table no commit writes leaves in (the
//! attempts, the wall root's nodes) has no root in any block. The name is written into a leaf and a head, and is never read
//! back: where a table is stored, its variant is where it is written.

use base::refusal::Refusal;

/// Each table once, with its number and its names. The number is given once and never moved or reused: a table stated by its
/// number is read back by `from_number`, one match, never by a search over the names. The names are its name in the store,
/// and on the seal's blocks table its count column, its root column and the two checks of that pair. The enum names each table at module level, where a program outside the crate can name
/// it; each method here is a match with no catch-all arm, so a table of the enum with no names here is a build error.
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

/// A table the seal keeps no root of and no commit writes leaves in: the wall's keys, their destruction, the sealers' seeds, the products'
/// logins, the seal's own blocks and the list of the walls a record founded. Its names are here, beside `Table`'s, so each table's name has one home; it is no `Table`, so no count or root
/// column on the blocks table is implied for it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unsealed {
    /// The sealer seeds table: each product's sealer's seed, in the secrets database.
    SealerSeeds,
    /// The product logins table: the password of each product's own login, in the secrets database.
    ProductLogins,
    /// The webhook seeds table: the seed of each webhook key of a product, one row for each key, in the secrets database (ADR 0014; ADR
    /// 0005: one key per endpoint).
    WebhookSeeds,
    /// The wall keys table: each wall's key, held by the key service.
    WallKeys,
    /// The destroyed wall keys table: each wall whose key was destroyed.
    WallKeysDestroyed,
    /// The seal's blocks table.
    SealBlocks,
    /// The founded walls table: the id of each wall the record founded.
    FoundedWalls,
}

impl Unsealed {
    /// The table's name in the store.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::SealerSeeds => "sealer_seeds",
            Self::ProductLogins => "product_logins",
            Self::WebhookSeeds => "webhook_seeds",
            Self::WallKeys => "wall_keys",
            Self::WallKeysDestroyed => "wall_keys_destroyed",
            Self::SealBlocks => "seal_blocks",
            Self::FoundedWalls => "founded_walls",
        }
    }
}
