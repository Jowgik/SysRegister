//! A wall whose listing names an entry with no key has a head the store cannot name: the read is refused, never answered as a wall with
//! no head, which a sealer would sign again from its first block. The store is a socket of the test's own that answers one listing, so
//! no `MinIO` and no AWS account is touched. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{Credentials, Region};
use base::id::{self, Uuid};
use seal::head::{Anchored, HeadSource};
use seal::refusal::Refusal;
use sealer::s3::{S3Heads, Trust, https_client};
use sealer::signing::Sealer;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;
use support::failure::Failure;

/// Answer the one request that comes to `listener` with a listing that holds `entries`.
fn answered(listener: &TcpListener, entries: &str) -> Result<(), Failure> {
    let (mut stream, _from) = listener.accept()?;
    let mut asked: Vec<u8> = Vec::new();
    let mut part = [0_u8; 1_024];
    while !asked.windows(4).any(|end| end == b"\r\n\r\n") {
        let count = stream.read(&mut part)?;
        if count == 0 {
            return Err(Failure::missing("end of the request's headers", &asked));
        }
        asked.extend(part.iter().take(count));
    }
    let body = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListVersionsResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><IsTruncated>false</IsTruncated>{entries}</ListVersionsResult>");
    let answer = format!("HTTP/1.1 200 OK\r\ncontent-type: application/xml\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
    Ok(stream.write_all(answer.as_bytes())?)
}

/// What a head store answers for the latest head of a wall when its listing holds `entries`.
fn latest(entries: &'static str) -> Result<Result<Anchored, Refusal>, Failure> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let endpoint = format!("http://{}", listener.local_addr()?);
    let store = std::thread::spawn(move || answered(&listener, entries));
    let wall: Uuid = id::issue();
    let trust = Trust::from_env().map_err(|unconfigured| Failure::missing("trust of the environment", &unconfigured))?;
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    let got = runtime.block_on(async {
        let config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new("us-east-1"))
            .endpoint_url(endpoint)
            .credentials_provider(Credentials::new("test", "test", None, None, "the test's own"))
            .http_client(https_client(&trust)?)
            .force_path_style(true)
            .build();
        let heads = S3Heads::over(Client::from_conf(config), String::from("heads"), Duration::from_secs(1), Sealer::for_wall(wall, [7_u8; 32]).key());
        Ok::<_, Failure>(heads.latest(wall).await)
    })?;
    store.join().map_err(|_ended| Failure::missing("end by itself of the store's thread", &wall))??;
    Ok(got)
}

#[test]
fn correct_an_entry_listed_with_no_key_is_refused_and_never_read_as_no_head() -> Result<(), Failure> {
    let mut wrong = Vec::new();
    for (what, entries) in [
        ("a version with no key", "<Version><VersionId>one</VersionId><IsLatest>true</IsLatest></Version>"),
        ("a delete marker with no key", "<DeleteMarker><VersionId>one</VersionId><IsLatest>true</IsLatest></DeleteMarker>"),
    ] {
        match latest(entries)? {
            Err(Refusal::PublishVersionUnnamed) => {}
            other => wrong.push(Failure::unrefused(&Refusal::PublishVersionUnnamed, &other).within(what)),
        }
    }
    if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("listings read as something else", &wrong)) }
}

/// The control: a listing that holds nothing is a wall with no head.
#[test]
fn control_an_empty_listing_is_a_wall_with_no_head() -> Result<(), Failure> {
    match latest("")? {
        Ok(Anchored::Nothing) => Ok(()),
        other => Err(Failure::unequal("the latest head of an empty listing", &Anchored::Nothing, &other)),
    }
}
