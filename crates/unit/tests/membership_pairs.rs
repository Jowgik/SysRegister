//! Pair uniqueness of the node membership kind (design.md section 3: "A node kind declares: member kinds and counts; one member
//! at most once; pair uniqueness"; docs/design-gates.md gate 2: "A kind can declare pair uniqueness"). The good case sits beside each refusal, so a refusal cannot pass for the
//! wrong reason.

use base::id::{self, Uuid};
use std::collections::BTreeMap;
use unit::membership::{Count, Direction, Membership, Node, Pairs};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// The kind the old call `designed(members, nodes, per_node, per_member, direction)` stated: every node holds exactly `per_node`
/// members and every member is in exactly `per_member` nodes, in the one state of each side.
fn designed(per_node: usize, per_member: usize, direction: Direction) -> Result<Membership, Refusal> {
    Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], direction)?.rule("open", "member", Count::between(per_node, per_node)?, Count::between(per_member, per_member)?)?.declared()
}

/// Seven members and nodes of three members each, `lines` naming members by index.
fn nodes_of(lines: [[usize; 3]; 7]) -> Result<BTreeMap<Uuid, Node>, String> {
    let members: Vec<Uuid> = (0..7).map(|_each| id::issue()).collect();
    let mut held = BTreeMap::new();
    for line in lines {
        let mut node = Node::in_state("open");
        for index in line {
            node = node.with(*members.get(index).ok_or_else(|| String::from("no such member"))?, "member");
        }
        let _none_before = held.insert(id::issue(), node);
    }
    Ok(held)
}

const FANO: [[usize; 3]; 7] = [[0, 1, 2], [0, 3, 4], [0, 5, 6], [1, 3, 5], [1, 4, 6], [2, 3, 6], [2, 4, 5]];
const CYCLIC: [[usize; 3]; 7] = [[0, 1, 2], [1, 2, 3], [2, 3, 4], [3, 4, 5], [4, 5, 6], [5, 6, 0], [6, 0, 1]];

#[test]
fn correct_membership_a_pair_of_members_joins_once_and_a_pair_in_two_nodes_is_refused_jg1233() -> Result<(), String> {
    let once = designed(3, 3, Direction::Flat).map_err(shown)?.pairs_once();
    let any = designed(3, 3, Direction::Flat).map_err(shown)?;
    let fano = nodes_of(FANO)?;
    let cyclic = nodes_of(CYCLIC)?;
    let results = (once.admits(&fano), once.admits(&cyclic), any.admits(&cyclic), once.pairs(), any.pairs());
    if results == (Ok(()), Err(Refusal::PairRepeated), Ok(()), Pairs::Once, Pairs::Any) {
        Ok(())
    } else {
        Err(format!("a Fano plane held once, a cyclic design holding a pair twice refused, left unrefused without the rule: got {results:?}"))
    }
}

/// `base` to the power `exponent`, refused on overflow.
fn power(base: usize, exponent: usize) -> Result<usize, String> {
    let mut result: usize = 1;
    for _each in 0..exponent {
        result = result.checked_mul(base).ok_or_else(|| String::from("a power overflows"))?;
    }
    Ok(result)
}

/// The nodes of the grid of `k` values over `r` places: the members are the tuples of [k]^r, numbered by their digits in base
/// `k`, and a node is the set of members that agree on every place but one. Each is a list of member numbers.
fn grid(k: usize, r: usize) -> Result<Vec<Vec<usize>>, String> {
    let members = power(k, r)?;
    let mut nodes: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for member in 0..members {
        for place in 0..r {
            let step = power(k, place)?;
            let digit = member.checked_div(step).and_then(|whole| whole.checked_rem(k)).ok_or_else(|| String::from("k is zero"))?;
            let line = member.checked_sub(digit.checked_mul(step).ok_or_else(|| String::from("a digit overflows"))?).ok_or_else(|| String::from("a digit exceeds its member"))?;
            nodes.entry((place, line)).or_default().push(member);
        }
    }
    Ok(nodes.into_values().collect())
}

/// What the joins of a grid left: the nodes as held, the members' ids and each node's member numbers.
struct Joined {
    held: BTreeMap<Uuid, Node>,
    members: Vec<Uuid>,
    lines: Vec<Vec<usize>>,
}

/// Every join of the grid of `k` per node and `r` nodes per member, sent through `kind`'s own judge and then recorded as held. The
/// grid, the nodes' ids and the members' ids are returned for the control.
fn joined_all(kind: &Membership, k: usize, r: usize) -> Result<Joined, String> {
    let lines = grid(k, r)?;
    let members: Vec<Uuid> = (0..power(k, r)?).map(|_each| id::issue()).collect();
    let mut held: BTreeMap<Uuid, Node> = BTreeMap::new();
    let mut nodes: Vec<Uuid> = Vec::with_capacity(lines.len());
    for _line in &lines {
        let node = id::issue();
        let _none_before = held.insert(node, Node::in_state("open"));
        nodes.push(node);
    }
    for (node, line) in nodes.iter().zip(&lines) {
        for number in line {
            let member = *members.get(*number).ok_or_else(|| String::from("no such member"))?;
            kind.joined(&held, *node, member, "member").map_err(|refusal| format!("grid k={k} r={r}: the join of member {number} to its node is refused: {refusal:?}"))?;
            let before = held.get(node).cloned().ok_or_else(|| String::from("no such node"))?;
            let _before = held.insert(*node, before.with(member, "member"));
        }
    }
    Ok(Joined { held, members, lines })
}

#[test]
fn correct_membership_a_grid_of_k_per_node_and_r_nodes_per_member_joins_whole_under_pair_uniqueness_jg1233() -> Result<(), String> {
    let mut controls = 0_usize;
    for k in 1..=4 {
        for r in 1..=3 {
            let kind = designed(k, r, Direction::Flat).map_err(shown)?.pairs_once();
            let Joined { held, members, lines } = joined_all(&kind, k, r)?;
            kind.admits(&held).map_err(|refusal| format!("grid k={k} r={r}: the whole grid is refused: {refusal:?}"))?;
            let first = lines.iter().find(|line| line.len() >= 2).ok_or_else(|| String::from("a node holds fewer than two members"));
            if k >= 2 {
                // The control: a node of a looser kind (any counts, the same pair rule) takes the first two members of a node
                // that already holds both; the second join repeats their pair and must be refused with PairRepeated.
                let loose = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat)
                    .map_err(shown)?
                    .rule("open", "member", Count::any(), Count::any())
                    .map_err(shown)?
                    .declared()
                    .map_err(shown)?
                    .pairs_once();
                let Joined { held: mut grid_held, members: grid_members, lines: _lines } = joined_all(&loose, k, r)?;
                let pair = first?;
                let one = *grid_members.get(*pair.first().ok_or_else(|| String::from("no first"))?).ok_or_else(|| String::from("no such member"))?;
                let two = *grid_members.get(*pair.get(1).ok_or_else(|| String::from("no second"))?).ok_or_else(|| String::from("no such member"))?;
                let extra = id::issue();
                let _none_before = grid_held.insert(extra, Node::in_state("open"));
                let first_join = loose.joined(&grid_held, extra, one, "member");
                let _before = grid_held.insert(extra, Node::in_state("open").with(one, "member"));
                let second_join = loose.joined(&grid_held, extra, two, "member");
                if first_join != Ok(()) || second_join != Err(Refusal::PairRepeated) {
                    return Err(format!("grid k={k} r={r}: the control wants Ok then PairRepeated, got {first_join:?} then {second_join:?}"));
                }
                controls = controls.checked_add(1).ok_or_else(|| String::from("a count overflows"))?;
            }
            if members.len() != power(k, r)? {
                return Err(format!("grid k={k} r={r}: {} members, want k^r", members.len()));
            }
        }
    }
    if controls == 9 { Ok(()) } else { Err(format!("the control ran {controls} times, want 9 (k from 2 to 4, r from 1 to 3)")) }
}

#[test]
fn ssot_membership_the_pair_rule_is_read_back_from_what_the_act_declared() -> Result<(), String> {
    let once = designed(3, 3, Direction::Nested).map_err(shown)?.pairs_once();
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("lines", once.clone()).map_err(shown)?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    if *back.body() == once && back.body().pairs() == Pairs::Once { Ok(()) } else { Err(format!("read back {:?}", back.body())) }
}
