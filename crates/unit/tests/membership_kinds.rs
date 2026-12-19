//! A node membership kind declares its member kinds (design.md section 3; founder, 2026-11-27: "yes. build" on the membership lane): a
//! unit of a kind it does not name is refused, JG1348, and a body written before the kinds were named reads as it did.

use base::id::Uuid;
use unit::access::Access;
use unit::membership::{Count, Direction, MemberKinds, Membership, Stating};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::Body;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn plain() -> Result<Membership, String> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01), Sensitivity::NotSensitive, Access::Open, &["open"], &["item"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "item", Count::any(), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)
}

#[test]
fn correct_a_unit_of_a_kind_the_membership_does_not_name_is_refused_jg1348() -> Result<(), String> {
    let kind = plain()?.of_member_kinds(&["Vehicle", "Buyer"]).map_err(shown)?;
    let got = (kind.admits_kind("Vehicle"), kind.admits_kind("Buyer"), kind.admits_kind("Sale"));
    if got == (Ok(()), Ok(()), Err(Refusal::MemberKindNotDeclared)) && Refusal::MemberKindNotDeclared.code() == "JG1348" { Ok(()) } else { Err(format!("got {got:?}")) }
}

#[test]
fn correct_a_membership_that_names_no_member_kind_admits_any() -> Result<(), String> {
    let kind = plain()?;
    if kind.member_kinds() == &MemberKinds::Undeclared && kind.admits_kind("Anything") == Ok(()) { Ok(()) } else { Err(format!("got {:?}", kind.member_kinds())) }
}

#[test]
fn correct_no_member_kind_or_a_kind_twice_is_refused_at_declaration() -> Result<(), String> {
    let none = plain()?.of_member_kinds(&[]);
    let twice = plain()?.of_member_kinds(&["Vehicle", "Vehicle"]);
    if none == Err(Refusal::StatesNone) && twice == Err(Refusal::StateRepeated) { Ok(()) } else { Err(format!("got {none:?} and {twice:?}")) }
}

#[test]
fn compatible_a_body_without_member_kinds_is_the_bytes_it_always_was_and_reads_back_undeclared() -> Result<(), String> {
    let old = plain()?;
    let mut bytes = Vec::new();
    old.put(&mut bytes);
    let mut input: &[u8] = &bytes;
    let read = Membership::get(&mut input).map_err(shown)?;
    let named = plain()?.of_member_kinds(&["Vehicle"]).map_err(shown)?;
    let mut longer = Vec::new();
    named.put(&mut longer);
    let mut again: &[u8] = &longer;
    let back = Membership::get(&mut again).map_err(shown)?;
    if read == old && longer.starts_with(&bytes) && longer.len() > bytes.len() && back == named { Ok(()) } else { Err(String::from("the old body or the named body did not read back as written")) }
}
