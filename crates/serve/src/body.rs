//! A request's body, read whole up to the longest the front reads.

use contract::refusal::Refusal;
use hyper::body::{Body, Incoming};
use std::pin::Pin;

/// The longest body the front reads, in bytes.
pub const BODY_LONGEST: usize = 1_048_576;

/// The body, read whole, at most `BODY_LONGEST` bytes.
pub(crate) async fn body(mut incoming: Incoming) -> Result<Vec<u8>, Refusal> {
    let mut read = Vec::new();
    while let Some(frame) = std::future::poll_fn(|context| Pin::new(&mut incoming).poll_frame(context)).await {
        match frame.map_err(|_unread| Refusal::BodyUnread)?.into_data() {
            Ok(data) => {
                if read.len().checked_add(data.len()).ok_or(Refusal::BodyTooLong)? > BODY_LONGEST {
                    return Err(Refusal::BodyTooLong);
                }
                read.extend_from_slice(&data);
            }
            Err(_trailers) => return Err(Refusal::BodyUnread),
        }
    }
    Ok(read)
}
