//! How often a request to AWS is sent.

use aws_sdk_s3::config::retry::RetryConfig;
use base::limits::AWS_REQUEST_TRIES;

/// The one retry policy of every client over the AWS SDK: a request is sent at most `AWS_REQUEST_TRIES` times, the waits the SDK's own. It
/// is sent again only after what the SDK's standard mode calls transient or throttled: no answer, a 500, 502, 503 or 504, or a throttling
/// code. A store's refusal is none of these, so it is answered at once, and the failure of the last try is the one the caller gets. A
/// client given this reads neither `AWS_MAX_ATTEMPTS` nor `AWS_RETRY_MODE`.
#[must_use]
pub fn request_retry() -> RetryConfig {
    RetryConfig::standard().with_max_attempts(AWS_REQUEST_TRIES)
}
