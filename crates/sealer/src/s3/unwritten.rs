//! How the store answered a put it did not write.

use super::failed::failed;
use aws_sdk_s3::config::http::HttpResponse;
use aws_sdk_s3::error::{ProvideErrorMetadata, SdkError};
use seal::refusal::Refusal;

/// The status a store answers a conditional put with when the key exists (HTTP 412, precondition failed).
const KEY_EXISTS: u16 = 412;

/// The status a store answers a put with while another put for the same key is in flight (HTTP 409, conflict).
const PUT_IN_FLIGHT: u16 = 409;

/// How the store answered a conditional put it did not write, read once from its status: the key is taken (it exists, or
/// another put for it is in flight), so the key's head decides; or the put is refused with its own cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unwritten {
    /// The key exists or another put for it is in flight.
    KeyTaken,
    /// The store refused the put for another cause, or did not answer.
    Refused(Refusal),
}

impl Unwritten {
    pub(super) fn of<E: ProvideErrorMetadata>(failure: &SdkError<E, HttpResponse>) -> Self {
        match failure.raw_response().map(|response| response.status().as_u16()) {
            Some(KEY_EXISTS | PUT_IN_FLIGHT) => Self::KeyTaken,
            Some(_) | None => Self::Refused(failed(failure)),
        }
    }
}
