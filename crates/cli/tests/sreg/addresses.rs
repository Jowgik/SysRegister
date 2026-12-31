//! The addresses the command speaks to: TLS to any machine but this one, a certificate held to the system's roots.

use crate::scripted::User;
use cli::http::Front;
use std::path::Path;
use support::failure::{Failure, same};

/// Plain http is taken for this machine alone, and an address of neither form is none.
#[test]
fn enforced_plain_http_reaches_this_machine_alone() -> Result<(), Failure> {
    let cases = [
        ("https://shop.example", "taken"),
        ("https://shop.example/", "taken"),
        ("https://shop.example:8443", "taken"),
        ("http://127.0.0.1:4000", "taken"),
        ("http://localhost:4000/", "taken"),
        ("http://shop.example:80", "JG1607"),
        ("http://10.0.0.7:4000", "JG1607"),
        ("http://localhost.example:4000", "JG1607"),
        ("http://127.0.0.1", "JG1600"),
        ("https://", "JG1600"),
        ("https://shop.example/path", "JG1600"),
        ("https://dev@shop.example", "JG1600"),
        ("https://shop.example:port", "JG1600"),
        ("shop.example", "JG1600"),
        ("ftp://shop.example", "JG1600"),
    ];
    for (url, want) in cases {
        let got = match Front::at(url) {
            Ok(_front) => "taken",
            Err(refused) => refused.code(),
        };
        same("the address", got, want).map_err(|why| why.within(url))?;
    }
    Ok(())
}

/// A server whose certificate the system's roots do not hold is never spoken to (JG1607); under roots that hold it the exchange is made
/// and its answer, which is no JSON, is what is refused (JG1608). The server is the run's own head store, which speaks TLS under a
/// certificate authority of the run (`scripts/box/stack.sh`), and the roots are given by the variable the system's own tools read.
#[test]
fn enforced_a_certificate_is_held_to_the_roots() -> Result<(), Failure> {
    let store = std::env::var("AWS_ENDPOINT_URL").map_err(|why| Failure::variable("AWS_ENDPOINT_URL", why))?;
    let authority = std::env::var("HEAD_STORE_CA_FILE").map_err(|why| Failure::variable("HEAD_STORE_CA_FILE", why))?;
    let authority = Path::new(&authority);
    let held = std::fs::canonicalize(authority).map_err(|why| Failure::file(authority, why))?;
    let held = held.to_str().ok_or_else(|| Failure::missing("text in the authority's path", &held))?;
    let user = User::new()?;
    let login = ["login", "--console", store.as_str()];
    let _unheld = user.run(&login)?.failed("JG1607")?;
    let _held = user.runs(&login, &[("SSL_CERT_FILE", held)], "")?.failed("JG1608")?;
    same("a session of a server that is no console", &user.session().exists(), &false)
}
