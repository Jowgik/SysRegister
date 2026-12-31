//! `sreg login`, `whoami` and `logout`.

use crate::scripted::{Heard, Ran, Says, Scripted, Sent, User};
use serde_json::{Value, json};
use support::failure::{Failure, same};

/// The session the scripted console gives.
const TOKEN: &str = "s3ssionT0kenOfTheConsole";

/// The device code the scripted console gives, which signs in whoever polls with it.
const DEVICE_CODE: &str = "d3viceC0deNobodyIsShown";

/// The console's answer to an ask for a code, polled for with no wait, good for `lasts` seconds.
fn code(lasts: u64) -> Says {
    let body = json!({"device_code": DEVICE_CODE, "user_code": "ABCD2345", "verification_uri": "https://console.example/device", "verification_uri_complete": "https://console.example/device?user_code=ABCD2345", "expires_in": lasts, "interval": 0_u64});
    Says::whole(200, body)
}

/// The console's refusal of a poll, by its word.
fn word(error: &str) -> Says {
    Says::whole(400, json!({"error": error, "error_description": "scripted"}))
}

/// The console's answer to an approved poll.
fn approved() -> Says {
    Says::whole(200, json!({"access_token": TOKEN, "token_type": "Bearer", "expires_in": 604_800_u64, "scope": ""}))
}

/// Who the console says the session is.
fn me() -> Value {
    json!({"user": {"id": "u1", "email": "dev@example.test", "name": "Dev"}, "client": "sreg-cli"})
}

/// `user` signed in to a console of their own: what the login asked, and its run.
pub(crate) fn signed_in(user: &User) -> Result<(Vec<Heard>, Ran), Failure> {
    let console = Scripted::of(vec![code(600), word("authorization_pending"), approved(), Says::whole(200, me())])?;
    let ran = user.run(&["login", "--console", &console.url()])?;
    Ok((console.heard()?, ran))
}

/// The session file of `user` made to name `console`, so a verb after a login speaks to a console scripted for it.
pub(crate) fn session_at(user: &User, console: &Scripted) -> Result<(), Failure> {
    let folder = user.session().parent().map(std::path::Path::to_path_buf).ok_or_else(|| Failure::missing("folder of the session", &user.home))?;
    std::fs::create_dir_all(&folder).map_err(|why| Failure::file(&folder, why))?;
    std::fs::write(user.session(), json!({"console": console.url(), "token": TOKEN}).to_string()).map_err(|why| Failure::file(&user.session(), why))
}

/// The bearer session a request carried.
pub(crate) fn carries_the_session(heard: &Heard) -> Result<(), Failure> {
    same("the session a request carries", heard.header("authorization").as_slice(), &[format!("Bearer {TOKEN}").as_str()])
}

/// A login asks for a code under the one client the console accepts, tells the person the page and their code, polls until they approve,
/// then says who it is; neither the device code nor the session is printed.
#[test]
fn correct_a_login_waits_for_the_approval_and_says_who_it_is() -> Result<(), Failure> {
    let user = User::new()?;
    let (heard, ran) = signed_in(&user)?;
    let lines: Vec<&str> = heard.iter().map(|each| each.line.as_str()).collect();
    same("what a login asks", lines.as_slice(), &["POST /api/auth/device/code HTTP/1.1", "POST /api/auth/device/token HTTP/1.1", "POST /api/auth/device/token HTTP/1.1", "GET /api/cli/me HTTP/1.1"])?;
    let [asks, polls, _again, who] = heard.as_slice() else { return Err(Failure::missing("four requests", &heard)) };
    same("the ask for a code", &asks.json()?, &json!({"client_id": "sreg-cli"}))?;
    same("a poll", &polls.json()?, &json!({"grant_type": "urn:ietf:params:oauth:grant-type:device_code", "device_code": DEVICE_CODE, "client_id": "sreg-cli"}))?;
    same("the sessions sent before the approval", polls.header("authorization").as_slice(), &[])?;
    carries_the_session(who)?;
    same("who is signed in", &ran.json()?.get("user"), &me().get("user"))?;
    if !ran.err.contains("https://console.example/device") || !ran.err.contains("ABCD2345") {
        return Err(Failure::missing("page and code told to the person", &ran));
    }
    if ran.shows(TOKEN) || ran.shows(DEVICE_CODE) { Err(Failure::unequal("the secrets a login prints", "none", &ran)) } else { Ok(()) }
}

/// The session's file and its folder are their owner's alone.
#[cfg(unix)]
#[test]
fn privacy_the_session_is_readable_by_its_user_alone() -> Result<(), Failure> {
    use std::os::unix::fs::PermissionsExt as _;
    let user = User::new()?;
    let _ran = signed_in(&user)?.1.json()?;
    let file = user.session();
    let folder = file.parent().ok_or_else(|| Failure::missing("folder of the session", &file))?;
    for (at, mode) in [(file.as_path(), 0o600_u32), (folder, 0o700)] {
        let held = std::fs::metadata(at).map_err(|why| Failure::file(at, why))?.permissions().mode();
        same("the mode of the session's file and folder", &(held & 0o777), &mode)?;
    }
    let left = std::fs::read_dir(folder).map_err(|why| Failure::file(folder, why))?.count();
    same("the files beside the session", &left, &1)
}

/// A code the person denies, and one that expired, each end the login with the console's own word and keep no session.
#[test]
fn enforced_a_code_denied_or_expired_signs_nobody_in() -> Result<(), Failure> {
    for refused in ["access_denied", "expired_token"] {
        let user = User::new()?;
        let console = Scripted::of(vec![code(600), word("authorization_pending"), word(refused)])?;
        let message = user.run(&["login", "--console", &console.url()])?.failed("JG1609")?;
        let heard = console.heard()?;
        if !message.contains(refused) || heard.len() != 3 || user.session().exists() {
            return Err(Failure::unequal("a refused login", refused, &(message, heard.len(), user.session().exists())));
        }
    }
    Ok(())
}

/// A console that still says to wait after the time it gave its own code is given up, so a login never waits without end.
#[test]
fn correct_a_code_past_its_time_is_polled_no_more() -> Result<(), Failure> {
    let user = User::new()?;
    let console = Scripted::of(vec![code(0), word("authorization_pending")])?;
    let _message = user.run(&["login", "--console", &console.url()])?.failed("JG1608")?;
    same("the requests of a login whose code is past its time", &console.heard()?.len(), &2)
}

/// `whoami` asks the console the session is of; with no session, and with one the console ended, it is refused.
#[test]
fn correct_whoami_is_the_consoles_word() -> Result<(), Failure> {
    let user = User::new()?;
    let message = user.run(&["whoami"])?.failed("JG1601")?;
    if !message.contains("sreg login") {
        return Err(Failure::unequal("what a person not signed in is told", "sreg login", &message));
    }
    let console = Scripted::of(vec![Says { status: 200, body: me(), sent: Sent::Chunked }, Says::whole(401, json!({"error": "invalid_token"}))])?;
    session_at(&user, &console)?;
    same("who the session is", &user.run(&["whoami"])?.json()?.get("user"), &me().get("user"))?;
    let _ended = user.run(&["whoami"])?.failed("JG1609")?;
    for heard in console.heard()? {
        carries_the_session(&heard)?;
    }
    Ok(())
}

/// A reply cut before its length is refused, never read as a shorter one.
#[test]
fn correct_a_reply_cut_short_is_refused() -> Result<(), Failure> {
    let user = User::new()?;
    let console = Scripted::of(vec![Says { status: 200, body: me(), sent: Sent::Cut }])?;
    session_at(&user, &console)?;
    let _message = user.run(&["whoami"])?.failed("JG1608")?;
    same("the requests of one whoami", &console.heard()?.len(), &1)
}

/// `logout` ends the session at the console and takes it off this machine; one the console did not end is kept.
#[test]
fn enforced_a_logout_ends_the_session_at_the_console_first() -> Result<(), Failure> {
    let user = User::new()?;
    let console = Scripted::of(vec![Says::whole(503, json!({"error": "unavailable"})), Says::whole(200, json!({"success": true}))])?;
    session_at(&user, &console)?;
    let _refused = user.run(&["logout"])?.failed("JG1609")?;
    same("the session after a logout the console refused", &user.session().exists(), &true)?;
    same("the logout", &user.run(&["logout"])?.json()?.get("signed_out"), &Some(&json!(true)))?;
    same("the session after a logout", &user.session().exists(), &false)?;
    for heard in console.heard()? {
        same("what a logout asks", heard.line.as_str(), "POST /api/auth/sign-out HTTP/1.1")?;
        carries_the_session(&heard)?;
    }
    Ok(())
}
