//! What reads an issuer's documents.

use contract::refusal::Refusal;
use contract::webhook::Address;
use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;

/// What reads an issuer's documents: the server over https (`Https`), a test from the documents it holds.
pub trait Documents: Debug + Send + Sync {
    /// The document at `address`, whole.
    ///
    /// # Errors
    /// `IssuerKeysUnread` when it is not read.
    fn read<'a>(&'a self, address: &'a Address) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, Refusal>> + Send + 'a>>;
}
