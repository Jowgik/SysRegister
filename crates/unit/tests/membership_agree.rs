//! A Membership kind whose two sides contradict for a pair of states is refused at declaration with `DesignInconsistent` (JG1214)
//! (founder, 2026-11-18: "ok. agreed. refuse"): the node side requires at least 1 and the member side allows at most 0, or the
//! reverse. Nothing else is refused at declaration. Each refusal is checked by its variant, beside the good case.

use base::id::{self, Uuid};
use std::collections::BTreeMap;
use unit::membership::{Count, Direction, Membership, Node};
use unit::refusal::Refusal;

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// The auction kind: nodes are open or closed, members are bidders or winners. An open auction holds any bidders and at most one
/// winner; a closed one exactly one winner. `closed_winner` is the member side of (closed, winner): at most 0 is the mistaken kind
/// (a winner in at most 0 closed auctions), any is the correct one.
fn auction(closed_winner: Count) -> Result<Membership, Refusal> {
    Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "closed"], &["bidder", "winner"], Direction::Flat)?
        .rule("open", "bidder", Count::any(), Count::any())?
        .rule("open", "winner", Count::at_most(1), Count::any())?
        .rule("closed", "bidder", Count::any(), Count::any())?
        .rule("closed", "winner", Count::between(1, 1)?, closed_winner)?
        .declared()
}

/// `held` with `member` in `state` joined to `node`, as the writer records a join the judge accepted.
fn put(held: &mut BTreeMap<Uuid, Node>, node: Uuid, member: Uuid, state: &str) -> Result<(), String> {
    let before = held.get(&node).cloned().ok_or_else(|| String::from("no such node"))?;
    let _was = held.insert(node, before.with(member, state));
    Ok(())
}

/// An open auction with two bidders and the winner joined, as the judge accepted them, and the ids.
struct Auction {
    held: BTreeMap<Uuid, Node>,
    node: Uuid,
    winner: Uuid,
    bidders: [Uuid; 2],
}

/// The open auction `node` with two bidders, each join judged by `kind`.
fn opened(kind: &Membership) -> Result<Auction, String> {
    let node = id::issue();
    let bidders = [id::issue(), id::issue()];
    let mut held = BTreeMap::from([(node, Node::in_state("open"))]);
    for bidder in bidders {
        kind.joined(&held, node, bidder, "bidder").map_err(shown)?;
        put(&mut held, node, bidder, "bidder")?;
    }
    Ok(Auction { held, node, winner: id::issue(), bidders })
}

/// The auction as it is after the move to closed, the node holding what it held: what the judge is asked to settle.
fn closed(auction: &Auction, with_winner: bool) -> Result<BTreeMap<Uuid, Node>, String> {
    let mut node = Node::in_state("closed");
    for bidder in auction.bidders {
        node = node.with(bidder, "bidder");
    }
    if with_winner {
        node = node.with(auction.winner, "winner");
    }
    Ok(BTreeMap::from([(auction.node, node)]))
}

// The mistaken auction kind is refused, the correct one is declared and closes.

#[test]
fn the_mistaken_auction_is_refused_with_design_inconsistent() -> Result<(), String> {
    match auction(Count::at_most(0)) {
        Err(Refusal::DesignInconsistent) => Ok(()),
        other => Err(format!("want Err(DesignInconsistent), got {other:?}")),
    }
}

#[test]
fn the_reverse_pair_is_refused_with_design_inconsistent() -> Result<(), String> {
    let reverse = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "member", Count::at_most(0), Count::between(1, 1)?))
        .and_then(unit::membership::Stating::declared);
    match reverse {
        Err(Refusal::DesignInconsistent) => Ok(()),
        other => Err(format!("want Err(DesignInconsistent), got {other:?}")),
    }
}

#[test]
fn the_correct_auction_is_declared_and_closes() -> Result<(), String> {
    let kind = auction(Count::any()).map_err(shown)?;
    let opened = opened(&kind)?;
    let winner_joins = kind.joined(&opened.held, opened.node, opened.winner, "winner");
    let mut with_winner = opened.held.clone();
    put(&mut with_winner, opened.node, opened.winner, "winner")?;
    let closes = kind.node_moved(&with_winner, opened.node, "closed");
    let whole = kind.admits(&closed(&opened, true)?);
    let got = (winner_joins, closes, whole);
    if got == (Ok(()), Ok(()), Ok(())) { Ok(()) } else { Err(format!("the correct auction: winner joins, closes, the closed auction is admitted: got {got:?}")) }
}

#[test]
fn two_sides_that_both_allow_none_do_not_contradict_and_are_declared() -> Result<(), String> {
    let kind = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "member", Count::at_most(0), Count::at_most(0)))
        .and_then(unit::membership::Stating::declared);
    kind.map(|_declared| ()).map_err(shown)
}

// The grid and an exact-count graph are declared and every join is accepted.

/// The kind of exactly `per_node` per node and exactly `per_member` per member, in one state of each side.
fn exact(per_node: usize, per_member: usize) -> Result<Membership, Refusal> {
    Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat)?.rule("open", "member", Count::between(per_node, per_node)?, Count::between(per_member, per_member)?)?.declared()
}

fn power(base: usize, exponent: usize) -> Result<usize, String> {
    let mut result: usize = 1;
    for _each in 0..exponent {
        result = result.checked_mul(base).ok_or_else(|| String::from("a power overflows"))?;
    }
    Ok(result)
}

/// The nodes of the grid of `k` values over `r` places: members are the tuples of [k]^r, a node is the members agreeing on every
/// place but one.
fn grid(k: usize, r: usize) -> Result<Vec<Vec<usize>>, String> {
    let mut nodes: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for member in 0..power(k, r)? {
        for place in 0..r {
            let step = power(k, place)?;
            let digit = member.checked_div(step).and_then(|whole| whole.checked_rem(k)).ok_or_else(|| String::from("k is zero"))?;
            let line = member.checked_sub(digit.checked_mul(step).ok_or_else(|| String::from("a digit overflows"))?).ok_or_else(|| String::from("a digit exceeds its member"))?;
            nodes.entry((place, line)).or_default().push(member);
        }
    }
    Ok(nodes.into_values().collect())
}

/// Every join of `lines` over `members` sent through `kind`; the whole is then asked of `admits`.
fn all_joined(kind: &Membership, members: usize, lines: &[Vec<usize>]) -> Result<(), String> {
    let ids: Vec<Uuid> = (0..members).map(|_each| id::issue()).collect();
    let mut held: BTreeMap<Uuid, Node> = BTreeMap::new();
    let nodes: Vec<Uuid> = lines.iter().map(|_line| id::issue()).collect();
    for node in &nodes {
        let _none = held.insert(*node, Node::in_state("open"));
    }
    for (node, line) in nodes.iter().zip(lines) {
        for number in line {
            let member = *ids.get(*number).ok_or_else(|| String::from("no such member"))?;
            kind.joined(&held, *node, member, "member").map_err(|refusal| format!("the join of member {number} is refused: {refusal:?}"))?;
            put(&mut held, *node, member, "member")?;
        }
    }
    kind.admits(&held).map_err(|refusal| format!("the whole is refused: {refusal:?}"))
}

#[test]
fn the_grids_and_an_exact_count_graph_are_declared_and_every_join_is_accepted() -> Result<(), String> {
    for k in 1..=4 {
        for r in 1..=3 {
            let kind = exact(k, r).map_err(shown)?.pairs_once();
            all_joined(&kind, power(k, r)?, &grid(k, r)?).map_err(|failure| format!("grid k={k} r={r}: {failure}"))?;
        }
    }
    // An exact-count graph with no pair rule: a cycle of six members, each node two neighbours, each member in two nodes.
    let cycle: Vec<Vec<usize>> = vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 4], vec![4, 5], vec![5, 0]];
    all_joined(&exact(2, 2).map_err(shown)?, 6, &cycle).map_err(|failure| format!("the cycle of six: {failure}"))
}

#[test]
fn an_exact_count_kind_of_zero_per_node_and_one_per_member_is_refused() -> Result<(), String> {
    match exact(0, 1) {
        Err(Refusal::DesignInconsistent) => Ok(()),
        other => Err(format!("want Err(DesignInconsistent), got {other:?}")),
    }
}

#[test]
fn a_stored_kind_decodes_through_the_same_declaration() -> Result<(), String> {
    let kind = auction(Count::any()).map_err(shown)?;
    let (_shelf, version) = unit::shelf::Shelf::<Membership>::of(id::issue()).declared("auction", kind.clone()).map_err(shown)?;
    let back = common::read::<Membership>(unit::shelf::Class::Membership.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    if *back.body() == kind { Ok(()) } else { Err(String::from("the stored kind read back differently")) }
}
