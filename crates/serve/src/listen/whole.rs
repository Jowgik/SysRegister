//! The reading of a request's body whole.

use super::unread::Unread;
use hyper::body::{Body, Incoming};
use std::pin::Pin;

/// The body, read whole, at most `longest` bytes.
pub(super) async fn whole(mut incoming: Incoming, longest: usize) -> Result<Vec<u8>, Unread> {
    let mut read = Vec::new();
    while let Some(frame) = std::future::poll_fn(|context| Pin::new(&mut incoming).poll_frame(context)).await {
        match frame.map_err(|_broken| Unread::Broken)?.into_data() {
            Ok(data) => {
                if read.len().checked_add(data.len()).ok_or(Unread::TooLong)? > longest {
                    return Err(Unread::TooLong);
                }
                read.extend_from_slice(&data);
            }
            Err(_trailers) => return Err(Unread::Broken),
        }
    }
    Ok(read)
}
