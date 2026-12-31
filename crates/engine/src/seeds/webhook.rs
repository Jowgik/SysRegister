//! The names of the webhook seeds table of the secrets database, which a released step makes and a later one drops
//! (`steps::migrations`, steps 4 and 6). Nothing writes it or reads it: a webhook key's seed is a sensitive fact of the key's own unit (`webhook_key`; founder, 2026-12-22: "ok.").

use sea_query::Iden;

/// The webhook seeds table and its columns, named for the released steps that make it and drop it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookColumn {
    /// The table itself.
    Table,
    /// The webhook key's id.
    Key,
    /// The product the key is of.
    Product,
    /// The key's 32-byte seed.
    Seed,
}

impl Iden for WebhookColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::WebhookSeeds.name(),
            Self::Key => "key",
            Self::Product => "product",
            Self::Seed => "seed",
        }
    }
}
