//! An issuer's document read over https.

use super::dialing::dialed;
use super::documents::Documents;
use super::unfetched::Unfetched;
use crate::error_stream::named;
use base::limits::{ISSUER_DOCUMENT_BYTES, ISSUER_DOCUMENT_DEADLINE};
use contract::refusal::{Answered, Refusal};
use contract::webhook::Address;
use hyper::body::{Body, Incoming};
use hyper::client::conn::http1;
use hyper::header::{ACCEPT, HOST};
use hyper::{Request, Uri};
use hyper_util::rt::TokioIo;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::time::Duration;

/// The reading of an issuer's documents over https, each on a connection of its own. No redirect is followed: an answer that is not 200 is
/// no document.
#[derive(Debug)]
pub struct Https {
    deadline: Duration,
    longest: usize,
}

impl Https {
    /// The reading under the platform's limits, `ISSUER_DOCUMENT_DEADLINE` and `ISSUER_DOCUMENT_BYTES`: the one way to make it, so no
    /// reading is without them.
    pub(crate) const fn limited() -> Self {
        Self { deadline: ISSUER_DOCUMENT_DEADLINE, longest: ISSUER_DOCUMENT_BYTES }
    }

    /// The document at `address`, read within the deadline.
    async fn fetched(&self, address: &Address) -> Result<Vec<u8>, Unfetched> {
        tokio::time::timeout(self.deadline, got(address, self.longest)).await.map_err(|_late| Unfetched::TimedOut)?
    }
}

impl Documents for Https {
    fn read<'a>(&'a self, address: &'a Address) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, Refusal>> + Send + 'a>> {
        Box::pin(async move {
            self.fetched(address).await.map_err(|why| {
                named(format_args!("an issuer's document was not read: {why:?}"));
                Refusal::IssuerKeysUnread
            })
        })
    }
}

/// The document at `address`, at most `longest` bytes.
async fn got(address: &Address, longest: usize) -> Result<Vec<u8>, Unfetched> {
    let uri: Uri = address.as_str().parse().map_err(Unfetched::Uri)?;
    let authority = uri.authority().ok_or(Unfetched::Host)?.as_str().to_owned();
    let target = uri.path_and_query().ok_or(Unfetched::Host)?.as_str().to_owned();
    let stream = dialed(address, uri.port_u16()).await?;
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await.map_err(Unfetched::Exchange)?;
    let request = Request::get(target).header(HOST, authority).header(ACCEPT, "application/json").body(String::new()).map_err(Unfetched::Request)?;
    let mut answered = pin!(async move {
        let answer = sender.send_request(request).await.map_err(Unfetched::Exchange)?;
        if answer.status() != Answered::Whole.status() {
            return Err(Unfetched::Status(answer.status().as_u16()));
        }
        whole(answer.into_body(), longest).await
    });
    // The connection is driven beside the answer and dropped with it, so no task is left behind.
    let (mut connection, mut open) = (pin!(connection), true);
    poll_fn(|context| {
        if open && connection.as_mut().poll(context).is_ready() {
            open = false;
        }
        answered.as_mut().poll(context)
    })
    .await
}

/// The body, read whole, at most `longest` bytes.
async fn whole(mut incoming: Incoming, longest: usize) -> Result<Vec<u8>, Unfetched> {
    let mut read = Vec::new();
    while let Some(frame) = poll_fn(|context| Pin::new(&mut incoming).poll_frame(context)).await {
        match frame.map_err(Unfetched::Exchange)?.into_data() {
            Ok(data) => {
                if read.len().checked_add(data.len()).ok_or(Unfetched::TooLong)? > longest {
                    return Err(Unfetched::TooLong);
                }
                read.extend_from_slice(&data);
            }
            // Trailers are no part of the document: HTTP lets an issuer send them after it.
            Err(_trailers) => {}
        }
    }
    Ok(read)
}
