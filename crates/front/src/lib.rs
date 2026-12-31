//! The front's processes (ADR 0005 section 5): the server process's entry, reading its settings, resuming its writers against the head
//! store, opening its two databases and serving its one listener. The HTTP server and every route live in `serve`; the wire contract
//! lives in `contract`. This crate holds the two binaries and the process wiring they share, not a second name for either.

use engine::walls::Anchor;
use serve::error_stream::while_written;
use serve::listen::{self, Listening};
use serve::{BODY_LONGEST, Front, Settings, Stopped};
use std::convert::Infallible;
use std::io::Write as _;
use std::sync::Arc;

/// The front's server process: its settings from the environment, its writers resumed against the S3 head store, its two databases
/// opened, the address it listens on printed, and every connection served through the engine's one listen owner.
///
/// # Errors
/// `Stopped` naming the setting that is not set, the runtime that could not be built, the head store that is not configured, the
/// engine's refusal of a start, the address that could not be bound or read, and the stream that did not take a line.
pub async fn run() -> Result<(), Stopped> {
    let settings = Settings::from_environment()?;
    let front = Arc::new(Front::start(&settings, anchor().await?).await.map_err(Stopped::Start)?);
    let listener = tokio::net::TcpListener::bind(settings.address()).await.map_err(Stopped::Bind)?;
    let address = listener.local_addr().map_err(Stopped::Address)?;
    writeln!(std::io::stdout().lock(), "listening {address}").map_err(Stopped::Untold)?;
    let late = Arc::clone(&front);
    let answer = move |request| {
        let front = Arc::clone(&front);
        async move { front.answer_read(request).await }
    };
    let serving = listen::serve_late(Listening::server(listener, "the front"), BODY_LONGEST, answer, move |head| {
        let front = Arc::clone(&late);
        async move { front.answer_late(head).await }
    });
    let served: Result<Infallible, Stopped> = while_written(async { Ok(serving.await) }, Stopped::ErrorStream).await;
    match served? {}
}

/// The anchor this process's writers resume against: the head store over S3 the sealer writes its signed heads to, read under the
/// sealer's public key and with the credential the file `HEAD_STORE_CREDENTIAL_FILE` names, both named by the environment
/// (`sealer::s3::S3Heads::read_from_env`). A front with no head store does not start: no anchor is made up for it.
async fn anchor() -> Result<Anchor, Stopped> {
    let heads = sealer::s3::S3Heads::read_from_env().await.map_err(Stopped::HeadStore)?;
    let key = heads.key();
    Ok(Anchor::new(Arc::new(heads), key))
}
