//! A node membership kind declares its member kinds (design.md section 3; founder, 2026-11-27: "yes. build" on the membership lane): a
//! unit of a kind it does not name is refused, JG1348, and a body written before the kinds were named reads as it did.

use base::id::Uuid;
use support::failure::Failure;
use unit::access::Access;
use unit::membership::{Count, Direction, MemberKinds, Membership, Stating};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::Body;

fn plain() -> Result<Membership, Refusal> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01), Sensitivity::NotSensitive, Access::Open, &["open"], &["item"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "item", Count::any(), Count::any()))
        .and_then(Stating::declared)
}

#[test]
fn correct_a_unit_of_a_kind_the_membership_does_not_name_is_refused_jg1348() -> Result<(), Failure> {
    let kind = plain()?.of_member_kinds(&["Vehicle", "Buyer"])?;
    let got = (kind.admits_kind("Vehicle"), kind.admits_kind("Buyer"), kind.admits_kind("Sale"));
    let want = (Ok(()), Ok(()), Err(Refusal::MemberKindNotDeclared));
    if got == want && Refusal::MemberKindNotDeclared.code() == "JG1348" { Ok(()) } else { Err(Failure::unequal("two kinds named and one not, JG1348", &want, &got)) }
}

#[test]
fn correct_a_membership_that_names_no_member_kind_admits_any() -> Result<(), Failure> {
    let kind = plain()?;
    if kind.member_kinds() == &MemberKinds::Undeclared && kind.admits_kind("Anything") == Ok(()) { Ok(()) } else { Err(Failure::unequal("the member kinds, any admitted", &MemberKinds::Undeclared, kind.member_kinds())) }
}

#[test]
fn correct_no_member_kind_or_a_kind_twice_is_refused_at_declaration() -> Result<(), Failure> {
    let none = plain()?.of_member_kinds(&[]);
    let twice = plain()?.of_member_kinds(&["Vehicle", "Vehicle"]);
    if none == Err(Refusal::StatesNone) && twice == Err(Refusal::StateRepeated) { Ok(()) } else { Err(Failure::unequal("no member kind, and one twice", &(Refusal::StatesNone, Refusal::StateRepeated), &(none, twice))) }
}

#[test]
fn compatible_a_body_without_member_kinds_is_the_bytes_it_always_was_and_reads_back_undeclared() -> Result<(), Failure> {
    let old = plain()?;
    let mut bytes = Vec::new();
    old.put(&mut bytes);
    let mut input: &[u8] = &bytes;
    let read = Membership::get(&mut input)?;
    let named = plain()?.of_member_kinds(&["Vehicle"])?;
    let mut longer = Vec::new();
    named.put(&mut longer);
    let mut again: &[u8] = &longer;
    let back = Membership::get(&mut again)?;
    if read == old && longer.starts_with(&bytes) && longer.len() > bytes.len() && back == named { Ok(()) } else { Err(Failure::unequal("the old body and the named one read back as written, the named one extending the old", &(old, named, bytes), &(read, back, longer))) }
}
