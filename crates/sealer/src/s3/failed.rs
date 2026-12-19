//! The refusal of a request the store failed.

use aws_sdk_s3::config::http::HttpResponse;
use aws_sdk_s3::error::{ProvideErrorMetadata, SdkError};
use seal::refusal::{Answered, Refusal};

/// A request the store failed, by its cause: the status it answered with and the error code and message its answer named, or
/// `PublishUnreachable` when no answer came back. The SDK's error is non-exhaustive, so its cause is read through the one thing
/// every case states, whether a response came, and through the error metadata every S3 error carries.
pub(super) fn failed<E: ProvideErrorMetadata>(failure: &SdkError<E, HttpResponse>) -> Refusal {
    match failure.raw_response() {
        Some(response) => Refusal::PublishAnswered(Answered::new(response.status().as_u16(), failure.code().map(str::to_owned), failure.message().map(str::to_owned))),
        None => Refusal::PublishUnreachable,
    }
}
