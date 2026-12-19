//! An issuer's document read over https.

use super::dialing::dialed;
use super::documents::Documents;
use contract::refusal::Refusal;
use contract::webhook::Address;
use hyper::body::{Body, Incoming};
use hyper::client::conn::http1;
use hyper::header::{ACCEPT, HOST};
use hyper::{Request, StatusCode, Uri};
use hyper_util::rt::TokioIo;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::time::Duration;

/// How long one document may take, from the name's resolution to the last byte.
const DEADLINE: Duration = Duration::from_secs(5);

/// The longest document read, in bytes.
const LONGEST: usize = 262_144;

/// The reading of an issuer's documents over https, each on a connection of its own. No redirect is followed: an answer that is not 200 is
/// no document.
#[derive(Debug)]
pub struct Https {
    deadline: Duration,
    longest: usize,
}

impl Https {
    /// The reading under the server's own limits, `DEADLINE` and `LONGEST`: the one way to make it, so no reading is without them.
    pub(crate) const fn limited() -> Self {
        Self { deadline: DEADLINE, longest: LONGEST }
    }
}

impl Documents for Https {
    fn read<'a>(&'a self, address: &'a Address) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, Refusal>> + Send + 'a>> {
        Box::pin(async move { tokio::time::timeout(self.deadline, got(address, self.longest)).await.map_err(|_late| Refusal::IssuerKeysUnread)? })
    }
}

/// The document at `address`, at most `longest` bytes.
async fn got(address: &Address, longest: usize) -> Result<Vec<u8>, Refusal> {
    let uri: Uri = address.as_str().parse().map_err(|_no_uri| Refusal::IssuerKeysUnread)?;
    let authority = uri.authority().ok_or(Refusal::IssuerKeysUnread)?.as_str().to_owned();
    let target = uri.path_and_query().ok_or(Refusal::IssuerKeysUnread)?.as_str().to_owned();
    let stream = dialed(address, uri.port_u16()).await?;
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await.map_err(|_unshaken| Refusal::IssuerKeysUnread)?;
    let request = Request::get(target).header(HOST, authority).header(ACCEPT, "application/json").body(String::new()).map_err(|_unmade| Refusal::IssuerKeysUnread)?;
    let mut answered = pin!(async move {
        let answer = sender.send_request(request).await.map_err(|_unanswered| Refusal::IssuerKeysUnread)?;
        if answer.status() != StatusCode::OK {
            return Err(Refusal::IssuerKeysUnread);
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
async fn whole(mut incoming: Incoming, longest: usize) -> Result<Vec<u8>, Refusal> {
    let mut read = Vec::new();
    while let Some(frame) = poll_fn(|context| Pin::new(&mut incoming).poll_frame(context)).await {
        if let Ok(data) = frame.map_err(|_unread| Refusal::IssuerKeysUnread)?.into_data() {
            if read.len().saturating_add(data.len()) > longest {
                return Err(Refusal::IssuerKeysUnread);
            }
            read.extend_from_slice(&data);
        }
    }
    Ok(read)
}
