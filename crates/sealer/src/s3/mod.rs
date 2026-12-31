//! The head store over S3 (design.md section 8: the signed head is written to a store that is not the record's database; the
//! public anchor's second account, founder-rulings.md#hash-and-seal R9). One object per wall and head number, written once:
//! the write refuses a key that exists (`If-None-Match: *`) and carries Object Lock in compliance mode with a retention, so no
//! one, the sealer's host included, replaces or deletes a written head until its retention ends. The bucket is made with
//! Object Lock enabled; that is the operator's act, and a bucket without it refuses the write.
//!
//! The key is `heads/<wall>/<i64::MAX minus the number, 19 digits>`, so the store's own listing, which is in key order, gives
//! the wall's latest head first: the latest is one request, however many heads the wall holds. A bucket with Object Lock is
//! versioned: a head is the first version of its key, and a later version over it or a delete marker is never read. The object holds the head's 32
//! bytes then the signature's 64; its wall and number are its key's.
//!
//! The store's endpoint, region and credential come from the file `HEAD_STORE_CREDENTIAL_FILE` names, one `name=value` a line
//! under `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_REGION`, `AWS_SESSION_TOKEN`, `AWS_ENDPOINT_URL` and
//! `AWS_CREDENTIAL_EXPIRATION`, read anew on each SDK credential refresh so a host's pushed session reaches a running engine:
//! neither the process's environment nor the SDK's default chain (a profile, a web identity, the container's metadata) is
//! consulted, so no other key reaches the store. The bucket and the retention in days come from `HEAD_STORE_BUCKET` and
//! `HEAD_STORE_RETENTION_DAYS`, and for a reader the sealer's public key from the file `HEAD_STORE_SEALER_KEY_FILE` names.
//! Nothing is in the code. The client speaks HTTPS over rustls with
//! graviola as its crypto provider (Rust and Rust assembly, no C), and plain HTTP to an `http://` endpoint. It trusts the
//! operating system's root certificates, or, when `HEAD_STORE_CA_FILE` names a PEM file, only the certificates in that file.

mod body;
mod client;
mod connect;
pub mod credential;
pub mod credential_lines;
pub mod credential_name;
mod failed;
mod first_written;
pub mod heads;
pub mod held;
pub mod kept;
mod key_names;
pub mod page;
mod put;
mod reading;
mod request_retry;
pub mod settings;
mod source;
pub mod trust;
pub mod unconfigured;
pub mod unwritten;
mod written_once;

pub use body::body_bytes;
pub use client::https_client;
pub use credential::HeadCredential;
pub use credential_lines::{CredentialLines, LineRefused};
pub use credential_name::CredentialName;
pub use heads::S3Heads;
pub use held::Held;
pub use kept::{Earliest, Kept};
pub use page::{Markers, Page};
pub use request_retry::request_retry;
pub use trust::Trust;
pub use unconfigured::Unconfigured;
pub use unwritten::Unwritten;
