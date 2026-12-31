//! Signs this machine in to the console by its device flow (RFC 8628), says who it is signed in as, and signs it out.

use crate::Failure;
use crate::console::route::Route;
use crate::console::session::Session;
use crate::console::wire::{DeviceAuthorization, Me};
use crate::http::unanswered::{How, Illegible, Served};
use crate::http::{Address, Asked, Reply};
use crate::terminal::Terminal;
use serde_json::{Value, json};
use std::io::Write;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The one client the console's device flow accepts (jowgik-console src/auth.ts, `cliClientId`).
const CLIENT: &str = "sreg-cli";
/// The grant a device code is exchanged by.
const GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
/// What a poll waits longer by, once the console says it came too soon (RFC 8628 section 3.5).
const SLOWER: Duration = Duration::from_secs(5);
/// The seconds of a minute.
const MINUTE: u64 = 60;

/// What a poll for the session found.
pub enum Polled {
    /// The person approved: the session.
    Approved(Session),
    /// The person has not answered yet.
    Pending,
    /// The poll came too soon.
    TooSoon,
}

impl std::fmt::Debug for Polled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Approved(_) => "Approved",
            Self::Pending => "Pending",
            Self::TooSoon => "TooSoon",
        })
    }
}

/// `route` asked of `console` by nobody yet signed in.
fn asked(console: &Address, route: &Route, body: &Value) -> Result<Reply, Failure> {
    console.exchanged(Served::Console, &Asked { method: route.method(), path: &route.path(), headers: &[], body: Some(body) })
}

/// A reply of the console that is not what its route answers.
fn of_no_route(status: u16) -> Failure {
    Failure::FrontReplyUnread(Illegible { served: Served::Console, how: How::OfNoRoute(status) })
}

/// One poll with `device_code`. A code denied, expired or unknown is the console's refusal, with its own word.
fn polled(console: &Address, device_code: &str) -> Result<Polled, Failure> {
    let reply = asked(console, &Route::DeviceToken, &json!({"grant_type": GRANT, "device_code": device_code, "client_id": CLIENT}))?;
    let status = reply.status();
    if status == 200 {
        let Some(token) = reply.body().get("access_token").and_then(Value::as_str) else { return Err(of_no_route(status)) };
        return match Session::of(console.clone(), Zeroizing::new(token.to_owned())) {
            Some(session) => Ok(Polled::Approved(session)),
            None => Err(of_no_route(status)),
        };
    }
    let word = reply.body().get("error").and_then(Value::as_str);
    if word == Some("authorization_pending") {
        Ok(Polled::Pending)
    } else if word == Some("slow_down") {
        Ok(Polled::TooSoon)
    } else {
        Err(reply.refusing(Served::Console))
    }
}

/// The session the person approves for `code`, polled for at the pace the console names until it answers. The console says itself when
/// the code expired; one that still says to wait after the time it gave does not keep to its route.
fn approved(console: &Address, code: &DeviceAuthorization) -> Result<Session, Failure> {
    let (began, lasts) = (Instant::now(), Duration::from_secs(code.expires_in));
    let mut pace = Duration::from_secs(code.interval);
    loop {
        std::thread::sleep(pace);
        let last = began.elapsed() >= lasts;
        match polled(console, &code.device_code)? {
            Polled::Approved(session) => return Ok(session),
            Polled::Pending | Polled::TooSoon if last => return Err(of_no_route(400)),
            Polled::Pending => {}
            Polled::TooSoon => pace = pace.checked_add(SLOWER).ok_or_else(|| of_no_route(400))?,
        }
    }
}

/// `login`: a code asked for and told to the person on `told`, the session kept once they approve it, and who it is.
///
/// # Errors
/// As `Address::exchanged`; `FrontRefused` for a code denied or expired; `KeyFileUnwritten` when the session cannot be kept.
pub(crate) fn login(console: &Address, told: &mut impl Write) -> Result<Value, Failure> {
    let code: DeviceAuthorization = asked(console, &Route::DeviceCode, &json!({"client_id": CLIENT}))?.taken(Served::Console)?;
    writeln!(told, "Open {} and enter the code {}. It works once and expires in {} minutes.", code.verification_uri, code.user_code, code.expires_in.div_euclid(MINUTE))
        .and_then(|()| told.flush())
        .map_err(|untold| Failure::InputUnread(Terminal::Untold(untold.kind())))?;
    let session = approved(console, &code)?;
    session.keep()?;
    shown(&session)
}

/// Who `session` is, and at which console.
fn shown(session: &Session) -> Result<Value, Failure> {
    let me: Me = session.asked(&Route::Me, None)?.taken(Served::Console)?;
    Ok(json!({"console": session.console().to_string(), "user": me.user, "client": me.client}))
}

/// `whoami`: who this machine's session is, as the console says.
///
/// # Errors
/// `KeyFileUnread` when nobody is signed in; `FrontRefused` for a session the console ended.
pub(crate) fn whoami() -> Result<Value, Failure> {
    shown(&Session::read()?)
}

/// `logout`: the session ended at the console, then taken off this machine; one the console could not be told of is kept, so it is never
/// left alive with nobody holding it.
///
/// # Errors
/// `KeyFileUnread` when nobody is signed in; as `Address::exchanged`; `KeyFileUnwritten` when the file cannot be removed.
pub(crate) fn logout() -> Result<Value, Failure> {
    let session = Session::read()?;
    let ended: Value = session.asked(&Route::SignOut, Some(&json!({})))?.taken(Served::Console)?;
    if ended.get("success") != Some(&Value::Bool(true)) {
        return Err(of_no_route(200));
    }
    Session::forget()?;
    Ok(json!({"console": session.console().to_string(), "signed_out": true}))
}
