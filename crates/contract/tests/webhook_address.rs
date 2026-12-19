//! A webhook endpoint's address (`contract::webhook::Address`, ADR 0014; founder, 2026-12-17: "fix the security hole too"): only a
//! public https address is registered, and each refused address is refused with its own fault and the front's code JG1579.

use contract::refusal::Refusal;
use contract::webhook::{Address, AddressRefused};
use std::net::IpAddr;

/// `text` parsed: refused with `want`, or taken when `want` is none.
fn parsed(text: &str, want: Option<AddressRefused>) -> Result<(), String> {
    match (Address::parse(text), want) {
        (Ok(address), None) => {
            if address.as_str() == text {
                Ok(())
            } else {
                Err(format!("{text} was taken as {}", address.as_str()))
            }
        }
        (Err(refused), Some(wanted)) => {
            if refused == wanted {
                Ok(())
            } else {
                Err(format!("{text} was refused {refused:?}, not {wanted:?}"))
            }
        }
        (Ok(address), Some(wanted)) => Err(format!("{text} was taken as {address:?}, not refused {wanted:?}")),
        (Err(refused), None) => Err(format!("{text} was refused {refused:?}")),
    }
}

#[test]
fn a_public_https_address_is_taken() -> Result<(), String> {
    for text in [
        "https://hooks.example.com/jowgik",
        "HTTPS://hooks.example.com",
        "https://hooks.example.com:8443/in?from=jowgik#top",
        "https://93.184.216.34/hook",
        "https://[2606:2800:220:1:248:1893:25c8:1946]:443/hook",
    ] {
        parsed(text, None)?;
    }
    Ok(())
}

#[test]
fn an_address_that_is_not_https_is_refused() -> Result<(), String> {
    parsed("http://hooks.example.com", Some(AddressRefused::NotHttps))?;
    parsed("ftp://hooks.example.com", Some(AddressRefused::NotHttps))?;
    parsed("hooks.example.com", Some(AddressRefused::NotHttps))
}

#[test]
fn an_address_with_a_user_a_bad_character_or_a_bad_port_is_refused() -> Result<(), String> {
    parsed("https://user@hooks.example.com", Some(AddressRefused::UserInfo))?;
    parsed("https://hooks.example.com@127.0.0.1", Some(AddressRefused::UserInfo))?;
    parsed("https://hooks.example.com\\@127.0.0.1", Some(AddressRefused::Character))?;
    parsed("https://hooks.example .com", Some(AddressRefused::Character))?;
    parsed("", Some(AddressRefused::Character))?;
    parsed("https://127%2E0%2E0%2E1/", Some(AddressRefused::HostCharacter))?;
    parsed("https:///hook", Some(AddressRefused::HostEmpty))?;
    parsed("https://hooks.example.com:0", Some(AddressRefused::PortMalformed))?;
    parsed("https://hooks.example.com:65536", Some(AddressRefused::PortMalformed))?;
    parsed("https://hooks.example.com:", Some(AddressRefused::PortMalformed))?;
    parsed("https://[fe80::1%25eth0]/", Some(AddressRefused::Ipv6Malformed))
}

#[test]
fn an_ip_host_inside_a_box_or_its_network_is_refused() -> Result<(), String> {
    for (text, want) in [
        ("https://127.0.0.1/hook", AddressRefused::Loopback),
        ("https://127.1.2.3/hook", AddressRefused::Loopback),
        ("https://[::1]/hook", AddressRefused::Loopback),
        ("https://10.0.0.5/hook", AddressRefused::Private),
        ("https://172.16.0.1/hook", AddressRefused::Private),
        ("https://172.31.255.255/hook", AddressRefused::Private),
        ("https://192.168.1.1/hook", AddressRefused::Private),
        ("https://[fd00::1]/hook", AddressRefused::Private),
        ("https://[fc00::1]/hook", AddressRefused::Private),
        ("https://169.254.169.254/latest/meta-data", AddressRefused::LinkLocal),
        ("https://[fe80::1]/hook", AddressRefused::LinkLocal),
        ("https://[febf::1]/hook", AddressRefused::LinkLocal),
        ("https://0.0.0.0/hook", AddressRefused::Unspecified),
        ("https://[::]/hook", AddressRefused::Unspecified),
        ("https://224.0.0.1/hook", AddressRefused::Multicast),
        ("https://[ff02::1]/hook", AddressRefused::Multicast),
        ("https://255.255.255.255/hook", AddressRefused::Broadcast),
        ("https://[::ffff:169.254.169.254]/hook", AddressRefused::LinkLocal),
        ("https://[::ffff:127.0.0.1]/hook", AddressRefused::Loopback),
        ("https://[::ffff:10.1.2.3]/hook", AddressRefused::Private),
    ] {
        parsed(text, Some(want))?;
    }
    Ok(())
}

#[test]
fn a_number_written_as_a_host_another_way_is_refused() -> Result<(), String> {
    for text in ["https://2130706433/", "https://0x7f.1/", "https://0177.0.0.1/", "https://127.1/", "https://hooks.0x7f/", "https://example.123./"] {
        parsed(text, Some(AddressRefused::NumericHostNotDotted))?;
    }
    Ok(())
}

#[test]
fn a_resolved_address_is_judged_by_the_same_rule() -> Result<(), String> {
    for (text, want) in [
        ("169.254.169.254", Err(AddressRefused::LinkLocal)),
        ("127.0.0.1", Err(AddressRefused::Loopback)),
        ("::ffff:192.168.0.1", Err(AddressRefused::Private)),
        ("93.184.216.34", Ok(())),
        ("2606:2800:220:1:248:1893:25c8:1946", Ok(())),
    ] {
        let ip: IpAddr = text.parse().map_err(|unread| format!("{text}: {unread}"))?;
        let judged = Address::public(ip).map(|_public| ());
        if judged != want {
            return Err(format!("{text} judged {judged:?}, not {want:?}"));
        }
    }
    Ok(())
}

#[test]
fn a_refused_address_is_the_fronts_code_jg1579_with_its_fault() -> Result<(), String> {
    let refusal = Refusal::from(AddressRefused::LinkLocal);
    let shown = refusal.shown();
    if refusal.code() != "JG1579" || refusal.status().as_u16() != 400 {
        return Err(format!("the refusal is {} with status {}, not JG1579 with 400", refusal.code(), refusal.status()));
    }
    match shown.get("cause").and_then(|cause| cause.get("fault")).and_then(serde_json::Value::as_str) {
        Some("link_local") => Ok(()),
        Some(other) => Err(format!("the cause names {other}, not link_local: {shown}")),
        None => Err(format!("the reply shows no fault: {shown}")),
    }
}
